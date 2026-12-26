use std::path::Path;
use std::time::{Duration, Instant};

use strudel_atlas::{Atlas, SearchFilters};

#[test]
fn benchmark_loading_and_search() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let start = Instant::now();
    let atlas = Atlas::open(root).expect("open");
    let load = start.elapsed();

    let start = Instant::now();
    let res = atlas.search("jux", &SearchFilters::default(), 20);
    let search = start.elapsed();

    println!("load: {load:?}, search: {search:?}, results: {}", res.len());
    assert!(!res.is_empty());
    // Generous CI budget derived from the v0.2.0 baseline (release ~11 ms load,
    // ~0.5 ms search; debug ~50 ms / ~4 ms) rather than `as_secs()` truncation.
    assert!(load < Duration::from_secs(5), "dataset load took {load:?}");
    assert!(search < Duration::from_secs(2), "search took {search:?}");
}
