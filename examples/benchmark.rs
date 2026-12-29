//! Advisory percentile and memory baseline for the committed Atlas dataset.
//!
//! Run `make bench` to write `benchmarks/baseline.json`, or
//! `make bench-check` to compare a fresh sample set against that report.
//! No performance budget is encoded here: the harness establishes measured
//! evidence first, and any threshold must be approved separately.

use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use serde_json::{Value, json};
use strudel_atlas::{Atlas, SearchFilters, export};

const WARMUP: usize = 5;
const SAMPLES: usize = 30;
const EXPORT_SAMPLES: usize = 10;

fn percentile(sorted: &[f64], q: f64) -> f64 {
    assert!(!sorted.is_empty());
    let rank = (q * sorted.len() as f64).ceil() as usize - 1;
    sorted[rank.min(sorted.len() - 1)]
}

fn summarize(mut samples: Vec<f64>) -> Value {
    assert!(!samples.is_empty());
    samples.sort_by(|a, b| a.total_cmp(b));
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    json!({
        "samples": samples.len(),
        "min_ms": samples[0],
        "p50_ms": percentile(&samples, 0.50),
        "p95_ms": percentile(&samples, 0.95),
        "p99_ms": percentile(&samples, 0.99),
        "max_ms": samples[samples.len() - 1],
        "mean_ms": mean,
    })
}

fn measure<F: FnMut() -> usize>(warmup: usize, samples: usize, mut workload: F) -> Value {
    for _ in 0..warmup {
        workload();
    }
    let mut timings = Vec::with_capacity(samples);
    for _ in 0..samples {
        let started = Instant::now();
        let _ = workload();
        timings.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    summarize(timings)
}

/// Peak resident set size in KiB on Linux; unavailable elsewhere.
fn peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(value) = line.strip_prefix("VmHWM:") {
            return value.split_whitespace().next()?.parse().ok();
        }
    }
    None
}

fn cpu_model() -> Option<String> {
    let info = fs::read_to_string("/proc/cpuinfo").ok()?;
    for line in info.lines() {
        if let Some(value) = line.strip_prefix("model name") {
            return value.split_once(':').map(|(_, v)| v.trim().to_string());
        }
    }
    None
}

fn memory_total_bytes() -> Option<u64> {
    let info = fs::read_to_string("/proc/meminfo").ok()?;
    for line in info.lines() {
        if let Some(value) = line.strip_prefix("MemTotal:") {
            let kib: u64 = value.split_whitespace().next()?.parse().ok()?;
            return Some(kib * 1024);
        }
    }
    None
}

fn run_workloads(root: &Path) -> Value {
    let mut workloads = serde_json::Map::new();

    workloads.insert(
        "dataset_load".to_owned(),
        measure(WARMUP, SAMPLES, || {
            Atlas::open(root).map(|a| a.len()).unwrap_or(0)
        }),
    );

    let atlas = Atlas::open(root).expect("open committed dataset");
    workloads.insert(
        "exact_lookup".to_owned(),
        measure(WARMUP, SAMPLES, || {
            atlas.get("function.jux").is_some() as usize
        }),
    );
    workloads.insert(
        "alias_lookup".to_owned(),
        measure(WARMUP, SAMPLES, || {
            atlas.resolve_alias("sound").is_some() as usize
        }),
    );
    workloads.insert(
        "prefix_search".to_owned(),
        measure(WARMUP, SAMPLES, || {
            atlas.search("pol", &SearchFilters::default(), 20).len()
        }),
    );
    workloads.insert(
        "fuzzy_search".to_owned(),
        measure(WARMUP, SAMPLES, || {
            atlas.search("juxx", &SearchFilters::default(), 20).len()
        }),
    );
    let core = SearchFilters {
        package: Some("core".to_owned()),
        ..SearchFilters::default()
    };
    workloads.insert(
        "filtered_search".to_owned(),
        measure(WARMUP, SAMPLES, || atlas.search("a", &core, 50).len()),
    );
    workloads.insert(
        "relationship_lookup".to_owned(),
        measure(WARMUP, SAMPLES, || atlas.related("function.jux").len()),
    );
    workloads.insert(
        "compact_export".to_owned(),
        measure(1, EXPORT_SAMPLES, || {
            let entities: Vec<&strudel_atlas::model::Entity> = atlas.entities().values().collect();
            export::compact_json(&entities)
                .expect("compact export")
                .len()
        }),
    );

    json!({
        "environment": {
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "cpu_model": cpu_model(),
            "logical_cpus": std::thread::available_parallelism().map(|n| n.get()).ok(),
            "total_memory_bytes": memory_total_bytes(),
            "rustc_version": std::process::Command::new("rustc")
                .arg("--version")
                .output()
                .ok()
                .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string()),
            "crate_version": env!("CARGO_PKG_VERSION"),
            "dataset_entities": atlas.len(),
            "peak_rss_kib": peak_rss_kib(),
        },
        "method": {
            "warmup": WARMUP,
            "samples": SAMPLES,
            "export_samples": EXPORT_SAMPLES,
            "percentiles": "nearest-rank, ceil(q * n) - 1",
            "scope": "in-process library workloads on the committed dataset; no CLI or filesystem spawn in timed loops",
        },
        "workloads": workloads,
    })
}

fn compare(current: &Value, previous: &Value) {
    println!("Atlas benchmark comparison (advisory, no thresholds):");
    for (name, stats) in current["workloads"].as_object().expect("workloads") {
        let Some(before) = previous["workloads"].get(name) else {
            println!("  {name}: missing in baseline");
            continue;
        };
        let p50 = stats["p50_ms"].as_f64().unwrap_or(0.0);
        let p95 = stats["p95_ms"].as_f64().unwrap_or(0.0);
        let p99 = stats["p99_ms"].as_f64().unwrap_or(0.0);
        let b50 = before["p50_ms"].as_f64().unwrap_or(0.0);
        let b95 = before["p95_ms"].as_f64().unwrap_or(0.0);
        let b99 = before["p99_ms"].as_f64().unwrap_or(0.0);
        println!(
            "  {name}: p50 {p50:.3} ({b50:.3}) p95 {p95:.3} ({b95:.3}) p99 {p99:.3} ({b99:.3}) ms"
        );
    }
    println!(
        "  peak RSS: {:?} KiB (baseline {:?} KiB)",
        current["environment"]["peak_rss_kib"], previous["environment"]["peak_rss_kib"]
    );
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = std::env::args().collect();
    let mut check: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--check" => check = Some(PathBuf::from(iter.next().expect("--check path"))),
            "--out" => out = Some(PathBuf::from(iter.next().expect("--out path"))),
            other => panic!("unknown argument: {other}"),
        }
    }

    let current = run_workloads(&root);
    let checked = check.is_some();
    if let Some(path) = check {
        let previous: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read baseline"))
                .expect("parse baseline");
        compare(&current, &previous);
    }
    if let Some(path) = out.or_else(|| {
        if !checked {
            Some(root.join("benchmarks/baseline.json"))
        } else {
            None
        }
    }) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create benchmark directory");
        }
        fs::write(
            &path,
            format!(
                "{}\n",
                serde_json::to_string_pretty(&current).expect("serialize")
            ),
        )
        .expect("write baseline");
        println!("Wrote {}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::percentile;

    #[test]
    fn nearest_rank_percentiles_match_method() {
        let samples = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        assert_eq!(percentile(&samples, 0.50), 3.0);
        assert_eq!(percentile(&samples, 0.95), 5.0);
        assert_eq!(percentile(&samples, 0.99), 5.0);
    }
}
