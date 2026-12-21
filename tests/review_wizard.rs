use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use strudel_atlas::ingestion::load_candidates;
use strudel_atlas::review::{
    RESULTS_VERSION, Tier, Verdict, VerdictRecord, append_verdict, build_catalog, iso_timestamp,
    load_verdicts, render_case, write_case_fixture, write_proposal,
};

fn catalog() -> Vec<strudel_atlas::review::ReviewCase> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let candidates = load_candidates(&root.join("candidates")).expect("load candidates");
    build_catalog(&candidates)
}

#[test]
fn catalog_is_deterministic_and_escalating() {
    let cases = catalog();
    assert!(!cases.is_empty());
    assert_eq!(cases, catalog());

    let ids: BTreeSet<&str> = cases.iter().map(|case| case.case_id.as_str()).collect();
    assert_eq!(ids.len(), cases.len());

    for pair in cases.windows(2) {
        assert!(pair[0].tier <= pair[1].tier);
        assert!(pair[0].complexity <= pair[1].complexity);
        assert_eq!(pair[1].complexity, pair[1].tier.complexity());
    }
    assert_eq!(cases[0].tier, Tier::Baseline);
    assert_eq!(cases[0].complexity, 1);

    let baseline = cases
        .iter()
        .filter(|case| case.tier == Tier::Baseline)
        .count();
    assert_eq!(baseline, 3);
    for case in &cases {
        assert_eq!(case.steps.len(), 4);
        assert!(!case.check.is_empty());
        assert!(!case.commands.is_empty());
    }
}

#[test]
fn case_fixture_contains_steps_and_repeatable_commands() {
    let cases = catalog();
    let case = &cases[0];
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let candidates = load_candidates(&root.join("candidates")).unwrap();
    let entity = candidates
        .iter()
        .find(|entity| entity.id() == case.candidate_id)
        .unwrap();
    let rendered = render_case(case, entity);

    assert!(rendered.contains("1. "));
    assert!(rendered.contains("2. "));
    assert!(rendered.contains("Expected check:"));
    assert!(rendered.contains("# atlas info "));
    assert!(rendered.contains("```json"));

    let out = std::env::temp_dir().join("atlas_review_fixture_test");
    let _ = fs::remove_dir_all(&out);
    let path = write_case_fixture(case, entity, &out).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), rendered);
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn verdict_log_round_trips_for_resume() {
    let out = std::env::temp_dir().join("atlas_review_log_test");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    let path = out.join("results.jsonl");
    let cases = catalog();

    for (case, verdict) in [(&cases[0], Verdict::Accept), (&cases[1], Verdict::Defer)] {
        append_verdict(
            &path,
            &VerdictRecord {
                version: RESULTS_VERSION,
                timestamp: iso_timestamp(),
                case_id: case.case_id.clone(),
                status: verdict.status().to_string(),
                note: Some("test note".to_string()),
                title: Some(case.title.clone()),
                tier: Some(case.tier),
            },
        )
        .unwrap();
    }

    let records = load_verdicts(&path).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].status, "accept");
    assert_eq!(records[1].status, "defer");
    assert_eq!(records[0].version, RESULTS_VERSION);

    let proposal = out.join("proposal.json");
    write_proposal(&proposal, &records, &cases).unwrap();
    let value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(proposal).unwrap()).unwrap();
    assert_eq!(value["version"], RESULTS_VERSION);
    assert_eq!(value["accepted"].as_array().unwrap().len(), 1);
    assert_eq!(value["deferred"].as_array().unwrap().len(), 1);
    assert!(
        value["notice"]
            .as_str()
            .unwrap()
            .contains("requires separate approval")
    );

    let _ = fs::remove_dir_all(&out);
}
