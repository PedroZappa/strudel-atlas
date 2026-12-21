use std::fs;
use std::path::Path;

use serde_json::json;
use strudel_atlas::model::{Entity, InvocationKind, VerificationStatus};
use strudel_atlas::{Atlas, ingestion};

fn ingest_sample() -> ingestion::IngestResult {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = Atlas::open(root).expect("open canonical dataset");
    let sample = root.join("tests/fixtures/ingestion/live-docs-sample.json");
    ingestion::ingest_live_docs(&sample, "official.live-docs", &atlas)
        .expect("ingest pinned sample")
}

#[test]
fn ingests_new_entities_only() {
    let result = ingest_sample();
    assert_eq!(result.report.input_entries, 6);
    assert_eq!(result.report.candidates, 2);
    assert_eq!(result.report.skipped_existing, 1);
    assert_eq!(result.report.skipped_unsupported, 3);
    assert!(result.report.rejected.is_empty());

    let mut ids: Vec<&str> = result.candidates.iter().map(Entity::id).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["function.testglobal", "method.testmethod"]);
}

#[test]
fn candidates_use_original_metadata_without_upstream_text() {
    let result = ingest_sample();
    for entity in &result.candidates {
        let serialized = serde_json::to_string(entity).unwrap();
        assert!(
            !serialized.contains("UPSTREAM"),
            "upstream text leaked: {serialized}"
        );
        assert_eq!(
            entity.common().verification,
            VerificationStatus::DocumentationDerived
        );
        assert_eq!(
            entity.common().sources[0].source_id.as_str(),
            "official.live-docs"
        );
        assert!(entity.common().relationships.is_empty());
    }

    let function = result
        .candidates
        .iter()
        .find(|entity| entity.id() == "function.testglobal")
        .unwrap();
    let Entity::Function(function) = function else {
        panic!("expected function entity");
    };
    assert_eq!(function.common.aliases, ["tg", "testalias"]);
    assert_eq!(function.details.invocation, InvocationKind::GlobalFunction);
    assert_eq!(function.details.parameters.len(), 2);
    assert_eq!(
        function.details.parameters[0].parameter_type,
        "number | Pattern"
    );
    assert_eq!(function.details.parameters[0].description, None);
    assert_eq!(function.details.parameters[1].default, Some(json!(0)));
    assert_eq!(function.details.returns.as_deref(), Some("Pattern"));
    assert!(function.details.examples.is_empty());

    let method = result
        .candidates
        .iter()
        .find(|entity| entity.id() == "method.testmethod")
        .unwrap();
    let Entity::Method(method) = method else {
        panic!("expected method entity");
    };
    assert_eq!(method.details.invocation, InvocationKind::PatternMethod);
    assert!(method.details.examples.is_empty());
}

#[test]
fn ingestion_is_deterministic() {
    let a = serde_json::to_string(&ingest_sample().candidates).unwrap();
    let b = serde_json::to_string(&ingest_sample().candidates).unwrap();
    assert_eq!(a, b);
}

#[test]
fn candidate_files_are_written_without_touching_canonical_data() {
    let result = ingest_sample();
    let out = std::env::temp_dir().join("atlas_ingest_candidates_test");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();

    let (written, skipped) = ingestion::write_candidates(&result.candidates, &out).unwrap();
    assert_eq!((written, skipped), (2, 0));
    assert!(out.join("functions/function.testglobal.json").exists());
    assert!(out.join("methods/method.testmethod.json").exists());

    let (written, skipped) = ingestion::write_candidates(&result.candidates, &out).unwrap();
    assert_eq!((written, skipped), (0, 2));

    let _ = fs::remove_dir_all(&out);
}
