use std::path::Path;

use strudel_atlas::{Atlas, SearchFilters};

#[test]
fn exact_id_ranks_first() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open");
    let res = atlas.search("function.cat", &SearchFilters::default(), 10);
    assert!(!res.is_empty());
    assert_eq!(res[0].entity_id, "function.cat");
}

#[test]
fn alias_search_finds_sound() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open");
    let res = atlas.search("s", &SearchFilters::default(), 10);
    assert!(res.iter().any(|r| r.entity_id == "function.sound"));
}

#[test]
fn prefix_search() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open");
    let res = atlas.search("pol", &SearchFilters::default(), 10);
    assert!(!res.is_empty());
}

#[test]
fn fuzzy_search() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open");
    let res = atlas.search("juxx", &SearchFilters::default(), 10);
    assert!(res.iter().any(|r| r.entity_id == "function.jux"));
}

#[test]
fn filters_by_package() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open");
    let f = SearchFilters {
        package: Some("core".to_string()),
        ..Default::default()
    };
    let res = atlas.search("a", &f, 50);
    for r in &res {
        assert_eq!(r.package.as_deref(), Some("core"));
    }
}

#[test]
fn symbol_search_mini_notation() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open");
    let res = atlas.search("[]", &SearchFilters::default(), 10);
    assert!(
        res.iter().any(|r| r.entity_id == "operator.mini.grouping"
            && r.match_type == strudel_atlas::search::MatchType::Symbol),
        "expected symbol match for []: {res:?}"
    );
    let euclid = atlas.search("(pulses,steps)", &SearchFilters::default(), 10);
    assert!(
        euclid
            .iter()
            .any(|r| r.entity_id == "operator.mini.euclidean"
                && r.match_type == strudel_atlas::search::MatchType::Symbol),
        "expected symbol match for (pulses,steps): {euclid:?}"
    );
}

#[test]
fn deterministic_ordering() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open");
    let a = atlas.search("pattern", &SearchFilters::default(), 20);
    let b = atlas.search("pattern", &SearchFilters::default(), 20);
    let ids_a: Vec<&str> = a.iter().map(|r| r.entity_id.as_str()).collect();
    let ids_b: Vec<&str> = b.iter().map(|r| r.entity_id.as_str()).collect();
    assert_eq!(ids_a, ids_b);
}

#[test]
fn short_circuit_preserves_match_priority_across_match_types() {
    let atlas = Atlas::open(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("open");
    let default = SearchFilters::default();
    let exact = atlas.search("function.jux", &default, 20);
    assert_eq!(
        exact[0].match_type,
        strudel_atlas::search::MatchType::ExactId
    );
    let fuzzy = atlas.search("juxx", &default, 20);
    assert!(
        fuzzy.iter().any(|r| r.entity_id == "function.jux"
            && r.match_type == strudel_atlas::search::MatchType::Fuzzy),
        "fuzzy match must survive the short-circuit: {fuzzy:?}"
    );
    let symbol = atlas.search("[]", &default, 20);
    assert!(
        symbol
            .iter()
            .any(|r| r.match_type == strudel_atlas::search::MatchType::Symbol)
    );
    let description = atlas.search("modulate the", &default, 50);
    assert!(
        description
            .iter()
            .any(|r| r.match_type == strudel_atlas::search::MatchType::Description),
        "description-only matches must survive the short-circuit"
    );
}
