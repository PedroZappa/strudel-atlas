use std::path::Path;
use std::time::Instant;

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
    // Baseline sanity: loading should be well under a second for this dataset.
    assert!(load.as_secs() < 5);
}
