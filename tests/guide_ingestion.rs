use std::fs;
use std::path::Path;

use serde_json::json;
use strudel_atlas::model::{Entity, EntityType, VerificationStatus};
use strudel_atlas::{Atlas, ingestion};

fn empty_catalog_atlas() -> Atlas {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sources = fs::read_to_string(root.join("sources/sources.json")).unwrap();
    let manifest = fs::read_to_string(root.join("data/manifest.json")).unwrap();
    Atlas::from_json_with_metadata("[]", &sources, &manifest).expect("catalog atlas")
}

fn sample() -> ingestion::IngestResult {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = empty_catalog_atlas();
    let fixture = root.join("tests/fixtures/ingestion/guides-sample.json");
    ingestion::ingest_guides(&fixture, "official.guide", &atlas).expect("ingest sample")
}

#[test]
fn extracts_page_and_section_candidates() {
    let result = sample();
    assert_eq!(result.report.input_entries, 2);
    assert_eq!(result.report.candidates, 4);
    assert_eq!(result.report.skipped_existing, 0);
    assert_eq!(result.report.skipped_unsupported, 0);

    let ids: Vec<&str> = result.candidates.iter().map(Entity::id).collect();
    assert!(ids.contains(&"tutorial.learn.mini-notation"));
    assert!(ids.contains(&"concept.learn.mini-notation.to-group"));
    assert!(ids.contains(&"tutorial.recipes.recipes"));
    assert!(ids.contains(&"recipe.recipes.recipes.arpeggios"));
}

#[test]
fn candidates_carry_bounded_prose_examples_attribution_and_relationships() {
    let result = sample();
    let page = result
        .candidates
        .iter()
        .find(|e| e.id() == "tutorial.learn.mini-notation")
        .unwrap();
    let common = page.common();
    assert_eq!(common.entity_type, EntityType::Tutorial);
    assert_eq!(
        common.verification,
        VerificationStatus::DocumentationDerived
    );
    assert_eq!(common.version, None);
    assert_eq!(common.schema_version, "1");
    assert_eq!(
        common.sources[0].source_id.as_str(),
        "official.guide.learn.mini-notation"
    );
    assert!(
        common
            .attribution
            .as_deref()
            .unwrap()
            .contains("AGPL-3.0-or-later")
    );
    assert!(
        common
            .description
            .as_deref()
            .unwrap()
            .contains("mini-notation & patterns")
    );
    assert!(
        common
            .relationships
            .iter()
            .any(|rel| rel.target == "tutorial.recipes.recipes")
    );
    assert!(
        common
            .relationships
            .iter()
            .any(|rel| rel.target == "concept.learn.mini-notation.to-group")
    );
    let Entity::Concept(basic) = page else {
        panic!("expected tutorial/basic entity");
    };
    assert_eq!(basic.examples.len(), 2);
    assert_eq!(basic.examples[0].code, "sound(\"bd sd\")");
    assert!(!basic.detail.as_deref().unwrap().contains("ignored()"));

    let recipe = result
        .candidates
        .iter()
        .find(|e| e.id() == "recipe.recipes.recipes.arpeggios")
        .unwrap();
    let value = serde_json::to_value(recipe).unwrap();
    assert_eq!(value["entity_type"], "recipe");
    assert_eq!(value["code"], "note(\"c eb g c4\").clip(2)");
    assert_eq!(value["complexity"], "beginner");
    assert_eq!(
        value["sources"][0]["source_id"],
        "official.guide.recipes.recipes"
    );
    assert_eq!(
        value["relationships"][0]["target"],
        "tutorial.recipes.recipes"
    );
}

#[test]
fn guide_ingestion_is_deterministic_and_writes_only_candidates() {
    let a = serde_json::to_string(&sample().candidates).unwrap();
    let b = serde_json::to_string(&sample().candidates).unwrap();
    assert_eq!(a, b);

    let out = std::env::temp_dir().join("atlas_guides_candidates_test");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    let (written, skipped) =
        ingestion::write_candidates(&sample().candidates, &out, false).unwrap();
    assert_eq!((written, skipped), (4, 0));
    assert!(
        out.join("concepts/tutorial.learn.mini-notation.json")
            .exists()
    );
    assert!(
        out.join("recipes/recipe.recipes.recipes.arpeggios.json")
            .exists()
    );
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn missing_catalog_source_is_reported_explicitly() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = empty_catalog_atlas();
    let fixture = root.join("tests/fixtures/ingestion/guides-sample.json");
    let error = ingestion::ingest_guides(&fixture, "official.missing", &atlas)
        .expect_err("missing catalog source must fail");
    assert!(error.to_string().contains("missing catalog source"));
}

#[test]
fn invalid_snapshot_is_rejected() {
    let atlas = empty_catalog_atlas();
    let out = std::env::temp_dir().join("atlas_guides_invalid_test.json");
    fs::write(&out, json!({"pages": []}).to_string()).unwrap();
    assert!(ingestion::ingest_guides(&out, "official.guide", &atlas).is_err());
    let _ = fs::remove_file(&out);
}

#[test]
fn nested_tags_do_not_leak_scripts_and_long_code_is_omitted() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = empty_catalog_atlas();
    let fixture = root.join("tests/fixtures/ingestion/guides-corruption.json");
    let result = ingestion::ingest_guides(&fixture, "official.guide", &atlas).unwrap();
    assert_eq!(result.report.candidates, 1);

    let page = &result.candidates[0];
    let value = serde_json::to_value(page).unwrap();
    let prose = format!("{}{}", value["description"], value["detail"]);
    assert!(prose.contains("Outer item"));
    assert!(prose.contains("Inner item"));
    for forbidden in [
        "astro:visible",
        "dispatchEvent",
        "IntersectionObserver",
        "ignored comment link",
    ] {
        assert!(
            !prose.contains(forbidden),
            "leaked {forbidden} into prose: {prose}"
        );
    }
    assert_eq!(value["examples"].as_array().unwrap().len(), 1);
    assert_eq!(value["examples"][0]["code"], "sound(\"bd\")");
    assert!(value["relationships"].as_array().unwrap().is_empty());
}

#[test]
fn internal_links_are_normalized_and_skipped_pages_do_not_dangle() {
    let atlas = empty_catalog_atlas();
    let html = "<article><div class=\"prose\"><h1 id=\"faq\">FAQ</h1>\
        <p>Intro prose about FAQ patterns and usage.</p>\
        <p>See <a href=\"https://strudel.cc/recipes/recipes/#arpeggios\">Recipes</a> and \
        <a href=\"/learn/faq/#what-is-a-hap\">anchor</a> and \
        <a href=\"/learn/missing/\">missing</a>.</p></div></article>";
    let snapshot = json!({
        "retrieved_at": "2026-12-26",
        "license": "AGPL-3.0-or-later",
        "attribution": "Strudel contributors; pinned page snapshot in sources/strudel-guides-current.json",
        "pages": [
            {"url": "https://strudel.cc/learn/faq/", "title": "FAQ", "html": html},
            {"url": "https://strudel.cc/recipes/recipes/", "title": "Recipes", "html": html}
        ]
    });
    let out = std::env::temp_dir().join(format!("atlas_guide_links_{}.json", std::process::id()));
    fs::write(&out, snapshot.to_string()).unwrap();

    let result = ingestion::ingest_guides(&out, "official.guide", &atlas).unwrap();
    let faq = result
        .candidates
        .iter()
        .find(|e| e.id() == "tutorial.learn.faq")
        .unwrap();
    let targets: Vec<&str> = faq
        .common()
        .relationships
        .iter()
        .map(|r| r.target.as_str())
        .collect();
    assert!(targets.contains(&"tutorial.recipes.recipes"), "{targets:?}");
    assert!(!targets.contains(&"tutorial.learn.faq"), "{targets:?}");
    assert!(
        !targets.iter().any(|t| t.contains("missing")),
        "{targets:?}"
    );
    let _ = fs::remove_file(&out);
}

#[test]
fn duplicate_derived_guide_ids_are_reported() {
    let atlas = empty_catalog_atlas();
    let html = "<article><div class=\"prose\"><h1 id=\"mini\">Mini</h1>\
        <p>Bounded prose describing the mini-notation reference page.</p></div></article>";
    let snapshot = json!({
        "retrieved_at": "2026-12-26",
        "license": "AGPL-3.0-or-later",
        "attribution": "Strudel contributors",
        "pages": [
            {"url": "https://strudel.cc/learn/mini-notation/", "title": "Mini 1", "html": html},
            {"url": "https://strudel.cc/learn/mini_notation/", "title": "Mini 2", "html": html}
        ]
    });
    let out = std::env::temp_dir().join(format!(
        "atlas_guide_duplicates_{}.json",
        std::process::id()
    ));
    fs::write(&out, snapshot.to_string()).unwrap();

    let error = ingestion::ingest_guides(&out, "official.guide", &atlas)
        .expect_err("duplicate derived IDs must be reported");
    assert!(
        error
            .to_string()
            .contains("duplicate guide ID: tutorial.learn.mini-notation"),
        "{error}"
    );
    let _ = fs::remove_file(&out);
}

#[test]
fn guide_extraction_sanitizes_control_characters() {
    let atlas = empty_catalog_atlas();
    let html = "<article><div class=\"prose\"><h1 id=\"faq\">FAQ</h1>\
        <p>Safe prose \u{1b}]0;spoofed title\u{07}\u{1b}[31mcontinues\u{1b}[0m here.</p>\
        <pre>sound(\"bd\")\u{0000}\u{1b}[32m</pre></div></article>";
    let snapshot = json!({
        "retrieved_at": "2026-12-26",
        "license": "AGPL-3.0-or-later",
        "attribution": "Strudel contributors; pinned page snapshot in sources/strudel-guides-current.json",
        "pages": [{"url": "https://strudel.cc/learn/faq/", "title": "FAQ", "html": html}]
    });
    let out =
        std::env::temp_dir().join(format!("atlas_guide_sanitize_{}.json", std::process::id()));
    fs::write(&out, snapshot.to_string()).unwrap();

    let result = ingestion::ingest_guides(&out, "official.guide", &atlas).unwrap();
    let value = serde_json::to_value(&result.candidates[0]).unwrap();
    assert_eq!(value["description"], "Safe prose continues here.");
    assert_eq!(value["examples"][0]["code"], "sound(\"bd\")");
    let _ = fs::remove_file(&out);
}

#[test]
fn license_drift_between_snapshot_and_catalog_is_reported() {
    let atlas = empty_catalog_atlas();
    let snapshot = json!({
        "retrieved_at": "2026-12-26",
        "license": "MIT",
        "attribution": "Strudel contributors; pinned page snapshot in sources/strudel-guides-current.json",
        "pages": [{"url": "https://strudel.cc/learn/faq/", "title": "FAQ", "html": "<article><div class=\"prose\"><p>Prose.</p></div></article>"}]
    });
    let out = std::env::temp_dir().join(format!("atlas_guide_license_{}.json", std::process::id()));
    fs::write(&out, snapshot.to_string()).unwrap();
    let error = ingestion::ingest_guides(&out, "official.guide", &atlas)
        .expect_err("license drift must be reported");
    assert!(
        error
            .to_string()
            .contains("license or attribution mismatch"),
        "{error}"
    );
    let _ = fs::remove_file(&out);
}

#[test]
fn pinned_guide_snapshot_produces_clean_candidates() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atlas = empty_catalog_atlas();
    let snapshot = root.join("sources/strudel-guides-current.json");
    let result = ingestion::ingest_guides(&snapshot, "official.guide", &atlas).unwrap();
    assert_eq!(result.report.input_entries, 26);
    assert_eq!(result.candidates.len(), 327);

    for entity in &result.candidates {
        let value = serde_json::to_value(entity).unwrap();
        let prose = format!(
            "{}{}{}",
            value["description"].as_str().unwrap_or_default(),
            value["detail"].as_str().unwrap_or_default(),
            value["purpose"].as_str().unwrap_or_default()
        );
        assert!(
            !prose.contains("astro:visible"),
            "JS leaked into {}",
            entity.id()
        );
        assert!(
            !prose.contains("window.dispatchEvent"),
            "JS leaked into {}",
            entity.id()
        );
        if let Some(code) = value["code"].as_str() {
            assert!(
                !code.contains('…'),
                "truncated recipe code in {}",
                entity.id()
            );
        }
        if let Some(examples) = value["examples"].as_array() {
            for example in examples {
                assert!(
                    !example["code"].as_str().unwrap_or_default().contains('…'),
                    "truncated example code in {}",
                    entity.id()
                );
            }
        }
    }
}
