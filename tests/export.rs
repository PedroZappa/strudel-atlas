use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn export_files_exist_and_valid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let json_path = root.join("generated/dataset.json");
    assert!(json_path.exists());
    let text = fs::read_to_string(&json_path).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(v.is_array());
    assert_eq!(v.as_array().unwrap().len(), 91);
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
