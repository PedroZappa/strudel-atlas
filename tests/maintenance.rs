use std::fs;

use strudel_atlas::maintenance;

#[test]
fn compare_detects_added_removed() {
    let tmp = std::env::temp_dir().join("atlas_maint_test");
    let old = tmp.join("old");
    let new = tmp.join("new");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(old.join("data/functions")).unwrap();
    fs::create_dir_all(new.join("data/functions")).unwrap();

    let entity = r#"{"id":"function.foo","entity_type":"function","name":"foo","description":null,"aliases":[],"categories":[],"tags":[],"package":null,"sources":[],"relationships":[],"verification":"unverified","version":null,"schema_version":"1","invocation":"global_function"}"#;
    fs::write(old.join("data/functions/foo.json"), entity).unwrap();
    let entity2 = r#"{"id":"function.bar","entity_type":"function","name":"bar","description":null,"aliases":[],"categories":[],"tags":[],"package":null,"sources":[],"relationships":[],"verification":"unverified","version":null,"schema_version":"1","invocation":"global_function"}"#;
    fs::write(new.join("data/functions/bar.json"), entity2).unwrap();

    let report = maintenance::compare_datasets(&old, &new);
    assert!(report.added.contains(&"function.bar".to_string()));
    assert!(report.removed.contains(&"function.foo".to_string()));

    let rendered = maintenance::render_report(&report);
    assert!(rendered.contains("Added: 1"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn compare_detects_modified_records() {
    let tmp = std::env::temp_dir().join("atlas_maint_modified_test");
    let old = tmp.join("old");
    let new = tmp.join("new");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(old.join("data/functions")).unwrap();
    fs::create_dir_all(new.join("data/functions")).unwrap();

    let base = r#"{"id":"function.foo","entity_type":"function","name":"foo","description":"%s","aliases":[],"categories":[],"tags":[],"package":null,"sources":[],"relationships":[],"verification":"unverified","version":null,"schema_version":"1","invocation":"global_function"}"#;
    fs::write(
        old.join("data/functions/foo.json"),
        base.replace("%s", "old"),
    )
    .unwrap();
    fs::write(
        new.join("data/functions/foo.json"),
        base.replace("%s", "new"),
    )
    .unwrap();

    let report = maintenance::compare_datasets(&old, &new);
    assert!(report.modified.contains(&"function.foo".to_string()));
    assert!(report.added.is_empty());
    assert!(report.removed.is_empty());
    assert!(maintenance::render_report(&report).contains("Modified: 1"));

    let _ = fs::remove_dir_all(&tmp);
}
