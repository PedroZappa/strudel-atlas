use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use strudel_atlas::model::{
    AudioEntity, BasicEntity, EntityCommon, ExampleEntity, FunctionEntity, MethodEntity,
    MiniNotationEntity, MusicTheoryEntity, PackageEntity, SourceRecord,
};

#[derive(Debug)]
enum Entity {
    Function(FunctionEntity),
    Method(MethodEntity),
    MiniNotation(MiniNotationEntity),
    Package(PackageEntity),
    Audio(AudioEntity),
    MusicTheory(MusicTheoryEntity),
    Concept(BasicEntity),
    Example(ExampleEntity),
}

impl Entity {
    fn common(&self) -> &EntityCommon {
        match self {
            Self::Function(e) => &e.common,
            Self::Method(e) => &e.common,
            Self::MiniNotation(e) => &e.common,
            Self::Package(e) => &e.common,
            Self::Audio(e) => &e.common,
            Self::MusicTheory(e) => &e.common,
            Self::Concept(e) => &e.common,
            Self::Example(e) => &e.common,
        }
    }
}

fn deserialize_entity(value: &Value) -> Result<Entity, String> {
    let entity_type = value
        .get("entity_type")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing entity_type".to_string())?;

    match entity_type {
        "function" => serde_json::from_value(value.clone())
            .map(Entity::Function)
            .map_err(|e| e.to_string()),
        "method" => serde_json::from_value(value.clone())
            .map(Entity::Method)
            .map_err(|e| e.to_string()),
        "mini_notation_operator" | "mini_notation_construct" => {
            serde_json::from_value(value.clone())
                .map(Entity::MiniNotation)
                .map_err(|e| e.to_string())
        }
        "package" | "module" | "protocol" | "output_backend" => {
            serde_json::from_value(value.clone())
                .map(Entity::Package)
                .map_err(|e| e.to_string())
        }
        "synthesizer" | "oscillator" | "instrument" | "sample" | "sample_bank" | "effect"
        | "filter" | "envelope" | "modulator" => serde_json::from_value(value.clone())
            .map(Entity::Audio)
            .map_err(|e| e.to_string()),
        "note" | "scale" | "chord" | "interval" | "voicing" | "tuning_system" => {
            serde_json::from_value(value.clone())
                .map(Entity::MusicTheory)
                .map_err(|e| e.to_string())
        }
        "concept" => serde_json::from_value(value.clone())
            .map(Entity::Concept)
            .map_err(|e| e.to_string()),
        "example" => serde_json::from_value(value.clone())
            .map(Entity::Example)
            .map_err(|e| e.to_string()),
        other => Err(format!("unsupported entity_type: {other}")),
    }
}

fn collect_json_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if !root.exists() {
        return files;
    }
    for entry in fs::read_dir(root).expect("read dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.is_dir() {
            files.extend(collect_json_files(&path));
        } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
            files.push(path);
        }
    }
    files
}

#[test]
fn dataset_validates() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest_path = root.join("data/manifest.json");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&manifest_path).expect("read manifest"))
            .expect("parse manifest");

    assert_eq!(manifest["schema_version"].as_str(), Some("1"));

    // Load source catalog.
    let sources_path = root.join("sources/sources.json");
    let sources: Vec<SourceRecord> =
        serde_json::from_str(&fs::read_to_string(&sources_path).expect("read sources"))
            .expect("parse sources");
    let source_ids: BTreeSet<String> = sources
        .iter()
        .map(|s| s.source_id.as_str().to_string())
        .collect();

    // Manifest domains: warn on missing directories, but do not fail.
    let data_root = root.join(manifest["data_root"].as_str().unwrap_or("data"));
    let mut missing_domains = Vec::new();
    if let Some(domains) = manifest["domains"].as_array() {
        for domain in domains {
            if let Some(path) = domain["path"].as_str() {
                let full = root.join(path);
                if !full.exists() {
                    missing_domains.push(path.to_string());
                }
            }
        }
    }
    if !missing_domains.is_empty() {
        println!("WARNING: missing manifest domains: {:?}", missing_domains);
    }

    // Load entities.
    let mut entities: Vec<(PathBuf, Entity)> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for file in collect_json_files(&data_root) {
        // Skip manifest if it lives under data/.
        if file.file_name().and_then(|s| s.to_str()) == Some("manifest.json") {
            continue;
        }
        let contents = match fs::read_to_string(&file) {
            Ok(c) => c,
            Err(e) => {
                errors.push(format!("{}: read error: {e}", file.display()));
                continue;
            }
        };
        let value: Value = match serde_json::from_str(&contents) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{}: json error: {e}", file.display()));
                continue;
            }
        };
        match deserialize_entity(&value) {
            Ok(entity) => entities.push((file, entity)),
            Err(e) => errors.push(format!("{}: {e}", file.display())),
        }
    }

    assert!(
        errors.is_empty(),
        "entity deserialization errors: {errors:#?}"
    );

    // ID uniqueness.
    let mut ids: HashMap<String, PathBuf> = HashMap::new();
    for (file, entity) in &entities {
        let id = entity.common().id.as_str().to_string();
        if let Some(prev) = ids.insert(id.clone(), file.clone()) {
            errors.push(format!(
                "duplicate id {id}: {} and {}",
                prev.display(),
                file.display()
            ));
        }
    }

    // Source integrity.
    for (file, entity) in &entities {
        for source in &entity.common().sources {
            if !source_ids.contains(source.source_id.as_str()) {
                errors.push(format!(
                    "{}: unknown source_id {}",
                    file.display(),
                    source.source_id
                ));
            }
        }
    }

    // Package ownership.
    let package_keys: BTreeSet<String> = entities
        .iter()
        .filter_map(|(_, e)| match e {
            Entity::Package(p) => Some(
                p.common
                    .id
                    .as_str()
                    .strip_prefix("package.")
                    .unwrap_or(p.common.id.as_str())
                    .to_string(),
            ),
            _ => None,
        })
        .collect();
    for (file, entity) in &entities {
        if let Some(pkg) = &entity.common().package {
            if !package_keys.contains(pkg) {
                errors.push(format!("{}: unknown package owner {}", file.display(), pkg));
            }
        }
    }

    // Alias consistency: no duplicate aliases within an entity.
    for (file, entity) in &entities {
        let mut seen = BTreeSet::new();
        for alias in &entity.common().aliases {
            if !seen.insert(alias.clone()) {
                errors.push(format!("{}: duplicate alias {}", file.display(), alias));
            }
        }
    }

    // Relationship integrity.
    let id_set: BTreeSet<String> = ids.keys().cloned().collect();
    for (file, entity) in &entities {
        for rel in &entity.common().relationships {
            if !id_set.contains(&rel.target) {
                errors.push(format!(
                    "{}: relationship target {} does not resolve",
                    file.display(),
                    rel.target
                ));
            }
        }
    }

    // schema_version consistency
    for (file, entity) in &entities {
        if entity.common().schema_version != "1" {
            errors.push(format!(
                "{}: unexpected schema_version {}",
                file.display(),
                entity.common().schema_version
            ));
        }
    }

    println!(
        "Dataset validation: {} entities, {} sources, {} ids, {} package owners",
        entities.len(),
        sources.len(),
        id_set.len(),
        package_keys.len()
    );

    assert!(errors.is_empty(), "dataset validation errors: {errors:#?}");
}
