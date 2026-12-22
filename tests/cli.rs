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

#[cfg(feature = "embedded-data")]
fn missing_root() -> String {
    std::env::temp_dir()
        .join(format!("strudel-atlas-no-dataset-{}", std::process::id()))
        .display()
        .to_string()
}

#[cfg(feature = "embedded-data")]
#[test]
fn cli_embedded_fallback_answers_read_only_queries() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let out = Command::new(bin)
        .args(["--root", &missing_root(), "search", "jux", "--limit", "2"])
        .output()
        .expect("run cli");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("function.jux"));
}

#[cfg(feature = "embedded-data")]
#[test]
fn cli_embedded_fallback_reports_sources_and_manifest() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let out = Command::new(bin)
        .args(["--root", &missing_root(), "dataset", "info"])
        .output()
        .expect("run cli");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("root: embedded"));
    assert!(stdout.contains("entities: 652"));
    assert!(stdout.contains("sources: 18"));
}

#[cfg(feature = "embedded-data")]
#[test]
fn cli_embedded_fallback_rejects_directory_backed_commands() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let out = Command::new(bin)
        .args(["--root", &missing_root(), "validate"])
        .output()
        .expect("run cli");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("requires a dataset root"));
}
