use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use strudel_atlas::Atlas;
use strudel_atlas::model::{Entity, SourceRecord};

fn deserialize_entity(value: &Value) -> Result<Entity, String> {
    serde_json::from_value(value.clone()).map_err(|e| e.to_string())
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
        if let Some(pkg) = &entity.common().package
            && !package_keys.contains(pkg)
        {
            errors.push(format!("{}: unknown package owner {}", file.display(), pkg));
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

#[test]
fn promoted_live_docs_entities_have_resolvable_package_owners() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = Atlas::open(root).expect("open dataset");
    let mut checked = 0;

    for entity in atlas.entities().values() {
        let from_live_docs = entity
            .common()
            .sources
            .iter()
            .any(|source| source.source_id.as_str() == "official.live-docs");
        if !from_live_docs {
            continue;
        }
        checked += 1;
        let package = entity
            .common()
            .package
            .as_deref()
            .unwrap_or_else(|| panic!("{} has no package owner", entity.id()));
        assert!(
            atlas.get(&format!("package.{package}")).is_some(),
            "{} references unknown package {package}",
            entity.id()
        );
        assert!(
            entity
                .common()
                .relationships
                .iter()
                .any(|relationship| { relationship.target == format!("package.{package}") }),
            "{} has no belongs_to_package relationship",
            entity.id()
        );
    }

    assert!(checked > 0, "no promoted live-docs entities found");
}

#[test]
fn upstream_alias_collisions_remain_visible_warnings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = strudel_atlas::Atlas::open(root).expect("canonical dataset");
    let report = strudel_atlas::validation::validate_dataset(&atlas);

    assert!(report.is_valid(), "dataset has errors: {:?}", report.errors);
    for alias in ["density", "seg", "sparsity"] {
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| warning.contains(&format!("alias.collision: '{alias}'"))),
            "missing expected upstream alias warning for {alias}"
        );
    }
}
