use std::process::Command;

#[test]
fn cli_search_runs() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let out = Command::new(bin)
        .args([
            "--root",
            env!("CARGO_MANIFEST_DIR"),
            "search",
            "jux",
            "--limit",
            "2",
        ])
        .output()
        .expect("run cli");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("function.jux"));
}

#[test]
fn cli_json_output() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let out = Command::new(bin)
        .args([
            "--root",
            env!("CARGO_MANIFEST_DIR"),
            "--format",
            "json",
            "dataset",
            "stats",
        ])
        .output()
        .expect("run cli");
    assert!(out.status.success());
}

#[test]
fn cli_missing_entity_exit_code() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let out = Command::new(bin)
        .args([
            "--root",
            env!("CARGO_MANIFEST_DIR"),
            "info",
            "function.nope",
        ])
        .output()
        .expect("run cli");
    assert!(!out.status.success());
}
