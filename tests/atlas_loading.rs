use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use strudel_atlas::{Atlas, SearchFilters, model::Entity};

#[test]
fn opens_canonical_dataset() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open dataset");
    assert!(atlas.len() >= 91);
    assert!(atlas.get("function.sound").is_some());
    assert!(!atlas.sources().is_empty());
}

#[test]
fn missing_entity_is_none() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open dataset");
    assert!(atlas.get("function.does_not_exist").is_none());
    assert!(atlas.relationships("function.does_not_exist").is_none());
}

#[test]
fn alias_resolution_works() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open dataset");
    // 's' is documented as an alias of 'sound'
    let resolved = atlas.resolve_alias("s");
    assert!(resolved.is_some(), "alias 's' should resolve");
    let targets = atlas.alias_targets("s");
    assert!(!targets.is_empty());
}

#[test]
fn relationship_retrieval_resolves_targets() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open dataset");
    let related = atlas.related("function.cat");
    // cat belongs to package.core
    assert!(!related.is_empty());
    for (rel, target) in &related {
        assert_eq!(rel.target, target.id());
    }
}

#[test]
fn package_and_category_filtering() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open dataset");
    let core = atlas.by_package("core");
    assert!(!core.is_empty());
    let pattern = atlas.by_category("pattern");
    assert!(!pattern.is_empty());
    // every result must actually match
    for e in &core {
        assert_eq!(e.common().package.as_deref(), Some("core"));
    }
    for e in &pattern {
        assert!(e.common().categories.iter().any(|c| c == "pattern"));
    }
}

#[test]
fn no_network_and_deterministic() {
    let a = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open dataset");
    let b = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open dataset");
    let ids_a: BTreeSet<&str> = a.entities().keys().map(String::as_str).collect();
    let ids_b: BTreeSet<&str> = b.entities().keys().map(String::as_str).collect();
    assert_eq!(ids_a, ids_b);
}

#[test]
fn embedded_dataset_supports_lookups_and_search() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = fs::read_to_string(root.join("generated/dataset.json")).unwrap();
    let atlas = Atlas::from_json(&json).expect("parse exported dataset");

    assert_eq!(atlas.len(), Atlas::open(root).unwrap().len());
    assert!(atlas.get("function.jux").is_some());
    assert!(atlas.resolve_alias("s").is_some());
    assert!(!atlas.related("function.jux").is_empty());
    assert!(!atlas.search("jux", &SearchFilters::default(), 5).is_empty());
}

#[cfg(feature = "embedded-data")]
#[test]
fn embedded_matches_directory_dataset_content() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let disk = Atlas::open(root).expect("directory dataset");
    let embedded = strudel_atlas::embedded::open().expect("embedded dataset");

    assert_eq!(embedded.len(), disk.len());
    assert_eq!(embedded.sources(), disk.sources());
    assert_eq!(embedded.manifest(), disk.manifest());
    for (id, entity) in disk.entities() {
        let embedded_entity = embedded
            .get(id)
            .unwrap_or_else(|| panic!("embedded dataset missing {id}"));
        assert_eq!(embedded_entity, entity, "embedded content differs for {id}");
    }
}

#[test]
fn from_entities_matches_file_loader() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let disk = Atlas::open(root).expect("open dataset");
    let entities: Vec<Entity> = disk.entities().values().cloned().collect();
    let memory = Atlas::from_entities(entities);

    assert_eq!(memory.len(), disk.len());
    assert_eq!(memory.aliases().len(), disk.aliases().len());
    assert_eq!(
        memory.by_package("core").len(),
        disk.by_package("core").len()
    );
    assert_eq!(
        memory.related("function.cat").len(),
        disk.related("function.cat").len()
    );
}

#[test]
fn from_json_rejects_non_dataset_payloads() {
    assert!(Atlas::from_json("{}").is_err());
    assert!(Atlas::from_json("[]not-json").is_err());
}

#[test]
fn mixed_dataset_with_unmapped_type_loads() {
    let recipe: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/valid/recipe.json")).unwrap();
    let concept: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/valid/common.json")).unwrap();
    let payload = serde_json::json!([recipe, concept]).to_string();

    let atlas = Atlas::from_json(&payload).expect("mixed dataset should load");
    assert_eq!(atlas.len(), 2);
    assert!(atlas.get(recipe["id"].as_str().unwrap()).is_some());
    assert!(atlas.get(concept["id"].as_str().unwrap()).is_some());
}
