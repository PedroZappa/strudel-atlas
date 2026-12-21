use std::fs;
use std::path::Path;

use serde_json::json;
use strudel_atlas::model::{Entity, InvocationKind, RelationshipType, VerificationStatus};
use strudel_atlas::{Atlas, ingestion};

fn ingest_sample() -> ingestion::IngestResult {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = Atlas::from_entities(Vec::new());
    let sample = root.join("tests/fixtures/ingestion/live-docs-sample.json");
    ingestion::ingest_live_docs(&sample, "official.live-docs", &atlas)
        .expect("ingest pinned sample")
}

#[test]
fn ingests_supported_new_entities() {
    let result = ingest_sample();
    assert_eq!(result.report.input_entries, 6);
    assert_eq!(result.report.candidates, 3);
    assert_eq!(result.report.skipped_existing, 0);
    assert_eq!(result.report.skipped_unsupported, 3);
    assert!(result.report.rejected.is_empty());

    let mut ids: Vec<&str> = result.candidates.iter().map(Entity::id).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        ["function.jux", "function.testglobal", "method.testmethod"]
    );
}

#[test]
fn candidates_copy_upstream_prose_with_credit() {
    let result = ingest_sample();
    for entity in &result.candidates {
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
    assert_eq!(
        function.details.parameters[0].description.as_deref(),
        Some("UPSTREAM_PARAM_SENTINEL")
    );
    assert_eq!(function.details.parameters[1].default, Some(json!(0)));
    assert_eq!(function.details.returns.as_deref(), Some("Pattern"));
    assert_eq!(function.details.examples.len(), 1);
    assert!(
        function.details.examples[0]
            .code
            .contains("UPSTREAM_EXAMPLE_SENTINEL")
    );
    let method = result
        .candidates
        .iter()
        .find(|entity| entity.id() == "method.testmethod")
        .unwrap();
    let Entity::Method(method) = method else {
        panic!("expected method entity");
    };
    assert_eq!(method.details.invocation, InvocationKind::PatternMethod);
    assert_eq!(method.details.examples.len(), 1);
    assert!(
        method.details.examples[0]
            .code
            .contains("UPSTREAM_METHOD_EXAMPLE_SENTINEL")
    );
}

#[test]
fn ingestion_adds_package_relationships() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = Atlas::open(root).unwrap();
    let sample = root.join("tests/fixtures/ingestion/live-docs-sample.json");
    let result = ingestion::ingest_live_docs(&sample, "official.live-docs", &atlas).unwrap();
    let function = result
        .candidates
        .iter()
        .find(|entity| entity.id() == "function.testglobal")
        .unwrap();
    assert_eq!(function.common().relationships.len(), 1);
    assert_eq!(
        function.common().relationships[0].relation,
        RelationshipType::BelongsToPackage
    );
    assert_eq!(function.common().relationships[0].target, "package.core");
    let credit = function.common().attribution.as_deref().unwrap();
    assert!(credit.contains("strudel.cc"));
    assert!(credit.contains("AGPL-3.0-or-later"));
}

#[test]
fn refresh_updates_existing_fields_and_adds_new_entities() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let canonical = Atlas::open(root).unwrap();
    let existing = ingest_sample()
        .candidates
        .into_iter()
        .find(|entity| entity.id() == "function.testglobal")
        .unwrap();
    let atlas = Atlas::from_entities(vec![
        existing,
        canonical.get("package.core").unwrap().clone(),
        canonical.get("package.pattern").unwrap().clone(),
    ]);
    let fixture = root.join("tests/fixtures/ingestion/live-docs-refresh.json");
    let result =
        ingestion::ingest_live_docs_refresh(&fixture, "official.live-docs-current", &atlas)
            .unwrap();
    assert_eq!(result.candidates.len(), 2);

    let updated = result
        .candidates
        .iter()
        .find(|entity| entity.id() == "function.testglobal")
        .unwrap();
    let Entity::Function(function) = updated else {
        panic!("expected function entity");
    };
    assert_eq!(function.common.aliases, ["tg2"]);
    assert_eq!(function.common.tags, ["pattern", "refreshed"]);
    assert_eq!(function.details.parameters[0].default, Some(json!(5)));
    assert_eq!(
        function.details.parameters[0].description.as_deref(),
        Some("UPSTREAM_PARAM_SENTINEL.")
    );
    assert_eq!(function.common.sources.len(), 2);
    assert_eq!(function.common.relationships[0].target, "package.core");
    assert!(
        serde_json::to_string(updated)
            .unwrap()
            .contains("UPSTREAM_REFRESH_SENTINEL")
    );

    let fresh = result
        .candidates
        .iter()
        .find(|entity| entity.id() == "function.freshone")
        .unwrap();
    assert_eq!(fresh.common().package.as_deref(), Some("pattern"));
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

    let (written, skipped) = ingestion::write_candidates(&result.candidates, &out, false).unwrap();
    assert_eq!((written, skipped), (3, 0));
    assert!(out.join("functions/function.testglobal.json").exists());
    assert!(out.join("methods/method.testmethod.json").exists());

    let (written, skipped) = ingestion::write_candidates(&result.candidates, &out, false).unwrap();
    assert_eq!((written, skipped), (0, 3));

    let (written, skipped) = ingestion::write_candidates(&result.candidates, &out, true).unwrap();
    assert_eq!((written, skipped), (3, 0));

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn candidate_validation_reports_collisions_and_unresolved_targets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = Atlas::open(root).unwrap();
    let report = ingestion::validate_candidates(&root.join("candidates"), &atlas).unwrap();
    assert!(
        report.errors.is_empty(),
        "candidate set should validate: {:#?}",
        report.errors
    );
}

#[test]
fn candidate_validation_detects_broken_records() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = Atlas::open(root).unwrap();
    let out = std::env::temp_dir().join("atlas_validate_broken_test");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(out.join("functions")).unwrap();

    let mut value = serde_json::to_value(&ingest_sample().candidates[0]).unwrap();
    value["sources"][0]["source_id"] = json!("unknown.source");
    value["aliases"] = json!(["s"]);
    value["package"] = json!("missing");
    value["relationships"] = json!([{
        "relation": "belongs_to_package",
        "target": "package.missing"
    }]);
    fs::write(
        out.join("functions/broken.json"),
        serde_json::to_string(&value).unwrap(),
    )
    .unwrap();

    let report = ingestion::validate_candidates(&out, &atlas).unwrap();
    assert_eq!(report.candidates, 1);
    for expected in [
        "unknown source_id",
        "alias conflicts with canonical data",
        "unknown package owner",
        "unresolved relationship target",
    ] {
        assert!(
            report.errors.iter().any(|error| error.contains(expected)),
            "missing error containing '{expected}': {:#?}",
            report.errors
        );
    }

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn promotion_dry_runs_before_applying() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = Atlas::open(root).unwrap();
    let base = std::env::temp_dir().join("atlas_promotion_test");
    let _ = fs::remove_dir_all(&base);
    let candidates = base.join("candidates");
    let data = base.join("data");
    fs::create_dir_all(&candidates).unwrap();
    fs::create_dir_all(data.join("functions")).unwrap();
    fs::create_dir_all(data.join("methods")).unwrap();

    let mut entities = ingest_sample().candidates;
    for entity in &mut entities {
        match entity {
            Entity::Function(entity) => entity.common.aliases.clear(),
            Entity::Method(entity) => entity.common.aliases.clear(),
            _ => {}
        }
    }
    ingestion::write_candidates(&entities, &candidates, false).unwrap();

    let dry = ingestion::promote_candidates(&candidates, &data, &atlas, false).unwrap();
    assert_eq!(dry.promoted, 2);
    assert_eq!(dry.updated, 1);
    assert_eq!(dry.removed_candidate_files, 0);
    assert!(!data.join("functions/function.testglobal.json").exists());

    let applied = ingestion::promote_candidates(&candidates, &data, &atlas, true).unwrap();
    assert_eq!(applied.promoted, 2);
    assert_eq!(applied.updated, 1);
    assert_eq!(applied.removed_candidate_files, 3);
    assert!(data.join("functions/function.testglobal.json").exists());
    assert!(data.join("methods/method.testmethod.json").exists());
    assert!(
        !candidates
            .join("functions/function.testglobal.json")
            .exists()
    );

    let mut updated = serde_json::to_value(atlas.get("function.jux").unwrap()).unwrap();
    updated["sources"] = json!([{ "source_id": "official.live-docs-current" }]);
    fs::create_dir_all(candidates.join("functions")).unwrap();
    fs::write(
        candidates.join("functions/function.jux.json"),
        serde_json::to_string(&updated).unwrap(),
    )
    .unwrap();
    fs::write(data.join("functions/function.jux.json"), "placeholder").unwrap();

    let report = ingestion::promote_candidates(&candidates, &data, &atlas, true).unwrap();
    assert_eq!(report.updated, 1);
    assert_eq!(report.promoted, 0);
    let text = fs::read_to_string(data.join("functions/function.jux.json")).unwrap();
    assert!(text.contains("official.live-docs-current"));

    let _ = fs::remove_dir_all(&base);
}
