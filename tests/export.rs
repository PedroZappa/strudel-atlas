use std::fs;
use std::path::Path;
use std::process::Command;

use strudel_atlas::Atlas;

#[test]
fn export_files_exist_and_valid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let json_path = root.join("generated/dataset.json");
    assert!(json_path.exists());
    let text = fs::read_to_string(&json_path).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(v.is_array());
    assert_eq!(
        v.as_array().unwrap().len(),
        Atlas::open(root).unwrap().len()
    );
}

#[test]
fn export_reproducible() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let root = env!("CARGO_MANIFEST_DIR");
    let a = Command::new(bin)
        .args(["--root", root, "export", "--format", "compact-json"])
        .output()
        .unwrap();
    let b = Command::new(bin)
        .args(["--root", root, "export", "--format", "compact-json"])
        .output()
        .unwrap();
    assert_eq!(a.stdout, b.stdout);
}

#[test]
fn export_preserves_package_upstream_versions() {
    use std::collections::BTreeMap;

    use strudel_atlas::model::Entity;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let exported: Vec<Entity> =
        serde_json::from_str(&fs::read_to_string(root.join("generated/dataset.json")).unwrap())
            .unwrap();

    let mut expected: BTreeMap<String, Option<String>> = BTreeMap::new();
    for entry in fs::read_dir(root.join("data/packages")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let value: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        expected.insert(
            value["id"].as_str().unwrap().to_string(),
            value["upstream_version"].as_str().map(str::to_string),
        );
    }

    let mut checked = 0;
    for entity in &exported {
        if let Entity::Package(package) = entity {
            assert_eq!(
                package.upstream_version,
                expected.get(package.common.id.as_str()).cloned().flatten(),
                "upstream_version mismatch for {}",
                package.common.id.as_str()
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no package entities were checked");
}

#[test]
fn export_metadata_matches_dataset() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let meta: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root.join("generated/dataset.meta.json")).unwrap(),
    )
    .unwrap();
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("data/manifest.json")).unwrap())
            .unwrap();
    let dataset: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("generated/dataset.json")).unwrap())
            .unwrap();
    let sources: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("sources/sources.json")).unwrap())
            .unwrap();

    assert_eq!(meta["dataset_version"], manifest["dataset_version"]);
    assert_eq!(meta["schema_version"], manifest["schema_version"]);
    assert_eq!(meta["entity_count"], dataset.as_array().unwrap().len());
    assert_eq!(meta["source_count"], sources.as_array().unwrap().len());
    assert_eq!(meta["export_format"], "entity-array");
    assert_eq!(meta["entity_export"], "generated/dataset.json");
    assert_eq!(meta["sources_export"], "generated/sources.json");
    assert_eq!(
        meta["live_docs_export"],
        "generated/live-docs-normalized.json"
    );
}

#[test]
fn sources_export_matches_catalog() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let canonical: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("sources/sources.json")).unwrap())
            .unwrap();
    let exported: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("generated/sources.json")).unwrap())
            .unwrap();

    assert_eq!(canonical, exported);
    for source in exported.as_array().unwrap() {
        assert!(
            source["url"].is_string(),
            "missing URL for {}",
            source["source_id"]
        );
        assert!(
            source["license"].is_string(),
            "missing license for {}",
            source["source_id"]
        );
        assert!(
            source["attribution"].is_string(),
            "missing attribution for {}",
            source["source_id"]
        );
    }
}

#[test]
fn committed_exports_match_live_cli_output() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let root = env!("CARGO_MANIFEST_DIR");
    for (format, file) in [
        ("json", "generated/dataset.json"),
        ("compact-json", "generated/dataset.compact.json"),
        ("markdown", "generated/reference.md"),
        ("meta", "generated/dataset.meta.json"),
        ("sources", "generated/sources.json"),
        (
            "live-docs-normalized",
            "generated/live-docs-normalized.json",
        ),
    ] {
        let output = Command::new(bin)
            .args(["--root", root, "export", "--format", format])
            .output()
            .unwrap();
        assert!(output.status.success(), "export {format} failed");
        assert_eq!(
            output.stdout,
            fs::read(Path::new(root).join(file)).unwrap(),
            "committed {file} does not match live {format} export"
        );
    }
}

#[test]
fn sources_export_reproducible() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let root = env!("CARGO_MANIFEST_DIR");
    let a = Command::new(bin)
        .args(["--root", root, "export", "--format", "sources"])
        .output()
        .unwrap();
    let b = Command::new(bin)
        .args(["--root", root, "export", "--format", "sources"])
        .output()
        .unwrap();
    assert_eq!(a.stdout, b.stdout);
}

#[test]
fn export_metadata_reproducible() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let root = env!("CARGO_MANIFEST_DIR");
    let a = Command::new(bin)
        .args(["--root", root, "export", "--format", "meta"])
        .output()
        .unwrap();
    let b = Command::new(bin)
        .args(["--root", root, "export", "--format", "meta"])
        .output()
        .unwrap();
    assert_eq!(a.stdout, b.stdout);
}
