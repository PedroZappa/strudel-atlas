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
    assert!(stdout.contains("entities: 985"));
    assert!(stdout.contains("sources: 45"));
}

#[test]
fn cli_json_search_uses_snake_case_enums() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let out = Command::new(bin)
        .args([
            "--root",
            env!("CARGO_MANIFEST_DIR"),
            "--format",
            "json",
            "search",
            "function.jux",
        ])
        .output()
        .expect("run cli");
    assert!(out.status.success());
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let first = &value[0];
    assert_eq!(first["entity_type"], "function");
    assert_eq!(first["match_type"], "exact_id");
    assert_eq!(first["verification"], "documentation_derived");
}

#[test]
fn cli_ingest_guides_writes_isolated_candidates_and_reports_errors() {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_atlas");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = std::env::temp_dir().join(format!("atlas_cli_guides_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("data")).unwrap();
    fs::create_dir_all(root.join("sources")).unwrap();
    fs::copy(
        repo.join("data/manifest.json"),
        root.join("data/manifest.json"),
    )
    .unwrap();
    fs::copy(
        repo.join("sources/sources.json"),
        root.join("sources/sources.json"),
    )
    .unwrap();
    let fixture = repo.join("tests/fixtures/ingestion/guides-sample.json");

    let run = |args: &[&str]| {
        Command::new(bin)
            .args(["--root", root.to_str().unwrap()])
            .args(args)
            .output()
            .expect("run cli")
    };

    let ok = run(&[
        "ingest-guides",
        fixture.to_str().unwrap(),
        "--source-id",
        "official.guide",
    ]);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(String::from_utf8_lossy(&ok.stdout).contains("candidates: 4"));
    assert!(
        root.join("candidates/concepts/tutorial.learn.mini-notation.json")
            .exists()
    );
    assert!(
        root.join("candidates/recipes/recipe.recipes.recipes.arpeggios.json")
            .exists()
    );
    assert_eq!(fs::read_dir(root.join("data")).unwrap().count(), 1);

    let json = run(&[
        "--format",
        "json",
        "ingest-guides",
        fixture.to_str().unwrap(),
        "--source-id",
        "official.guide",
        "--overwrite",
    ]);
    assert!(json.status.success());
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(value["written"], 4);

    let bad = run(&[
        "ingest-guides",
        fixture.to_str().unwrap(),
        "--source-id",
        "official.missing",
    ]);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("missing catalog source"));

    let _ = fs::remove_dir_all(&root);

    let missing_root: PathBuf =
        std::env::temp_dir().join(format!("atlas_missing_root_{}", std::process::id()));
    let embedded = Command::new(bin)
        .args([
            "--root",
            missing_root.to_str().unwrap(),
            "ingest-guides",
            fixture.to_str().unwrap(),
        ])
        .output()
        .expect("run cli");
    assert!(!embedded.status.success());
    let stderr = String::from_utf8_lossy(&embedded.stderr);
    assert!(
        stderr.contains("requires a dataset root") || stderr.contains("dataset not found"),
        "{stderr}"
    );
}

#[test]
fn cli_ingest_guides_rejects_canonical_data_output() {
    let bin = env!("CARGO_BIN_EXE_atlas");
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new(bin)
        .args([
            "--root",
            root,
            "ingest-guides",
            "tests/fixtures/ingestion/guides-sample.json",
            "--source-id",
            "official.guide",
            "--out",
            "data",
        ])
        .output()
        .expect("run cli");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("outside the canonical data/ directory"));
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

#[test]
fn cli_rejects_symlinked_dataset_paths() {
    use std::{fs, os::unix::fs::symlink};

    let bin = env!("CARGO_BIN_EXE_atlas");
    let root = env!("CARGO_MANIFEST_DIR");
    let temp = std::env::temp_dir().join(format!(
        "atlas-symlink-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    fs::create_dir_all(&temp).expect("create temp root");
    symlink(format!("{root}/data"), temp.join("data")).expect("symlink data");
    symlink(format!("{root}/sources"), temp.join("sources")).expect("symlink sources");
    let out = Command::new(bin)
        .args(["--root", temp.to_str().expect("temp path"), "search", "jux"])
        .output()
        .expect("run cli");
    assert!(
        !out.status.success(),
        "symlinked dataset root must be rejected"
    );
    let _ = fs::remove_dir_all(&temp);
}

#[test]
fn cli_rejects_candidate_out_through_symlinked_parent() {
    use std::{fs, os::unix::fs::symlink};

    let bin = env!("CARGO_BIN_EXE_atlas");
    let root = env!("CARGO_MANIFEST_DIR");
    let temp = std::env::temp_dir().join(format!(
        "atlas-out-link-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    fs::create_dir_all(&temp).expect("create temp dir");
    symlink(format!("{root}/data"), temp.join("alias")).expect("symlink alias");
    let out = Command::new(bin)
        .args([
            "--root",
            root,
            "ingest",
            "sources/strudel-docs-current.json",
            "--out",
            temp.join("alias/escape.json").to_str().expect("out path"),
        ])
        .output()
        .expect("run cli");
    assert!(
        !out.status.success(),
        "symlinked parent inside data/ must be rejected"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("outside the canonical data/"), "{stderr}");
    let _ = fs::remove_dir_all(&temp);
}

#[test]
fn cli_examples_sanitize_ansi_escapes() {
    use std::fs;

    let bin = env!("CARGO_BIN_EXE_atlas");
    let root = env!("CARGO_MANIFEST_DIR");
    let temp = std::env::temp_dir().join(format!(
        "atlas-ansi-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    fs::create_dir_all(temp.join("data/functions")).expect("create data dir");
    fs::create_dir_all(temp.join("sources")).expect("create sources dir");
    fs::copy(
        format!("{root}/sources/sources.json"),
        temp.join("sources/sources.json"),
    )
    .expect("copy sources");
    fs::copy(
        format!("{root}/data/manifest.json"),
        temp.join("data/manifest.json"),
    )
    .expect("copy manifest");
    let code = format!("note(\"c4\") {}RED{}", char::from(0x1b), char::from(0x1b));
    let mut entity: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(format!("{root}/data/functions/jux.json"))
            .expect("read template entity"),
    )
    .expect("parse template entity");
    entity["id"] = serde_json::json!("function.sanitize-demo");
    entity["name"] = serde_json::json!("sanitizeDemo");
    entity["examples"][0]["code"] = serde_json::json!(code);
    fs::write(
        temp.join("data/functions/function.sanitize-demo.json"),
        entity.to_string(),
    )
    .expect("write entity");
    let out = Command::new(bin)
        .args([
            "--root",
            temp.to_str().expect("temp path"),
            "examples",
            "sanitize",
        ])
        .output()
        .expect("run cli");
    assert!(out.status.success());
    assert!(!out.stdout.contains(&0x1b), "ANSI escape must be sanitized");
    let _ = fs::remove_dir_all(&temp);
}
