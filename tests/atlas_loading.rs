use std::collections::BTreeSet;
use std::path::Path;

use strudel_atlas::Atlas;

#[test]
fn opens_canonical_dataset() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open dataset");
    assert_eq!(atlas.len(), 91);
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
