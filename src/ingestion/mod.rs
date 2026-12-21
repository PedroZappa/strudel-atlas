//! Ingestion helpers for candidate data.

mod live_docs;

pub use live_docs::{
    IngestReport, IngestResult, IngestionError, ingest_live_docs, write_candidates,
};

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::model::Entity;

/// Load candidate entities from a directory (mirrors Atlas loader).
pub fn load_candidates(root: &Path) -> Result<Vec<Entity>, std::io::Error> {
    let mut out = Vec::new();
    collect(root, &mut out)?;
    Ok(out)
}

/// Normalize a raw JSON value into a canonical entity.
pub fn normalize_entity(value: &serde_json::Value) -> Result<Entity, String> {
    serde_json::from_value(value.clone()).map_err(|e| e.to_string())
}

/// Detect duplicate entity IDs in a candidate set.
pub fn detect_duplicates(entities: &[Entity]) -> Vec<String> {
    use std::collections::BTreeSet;
    let mut seen = BTreeSet::new();
    let mut dupes = Vec::new();
    for e in entities {
        if !seen.insert(e.id().to_string()) {
            dupes.push(e.id().to_string());
        }
    }
    dupes
}

/// Fetch a URL to a destination file using the system `curl`.
/// Returns an error if curl is unavailable or the request fails.
pub fn fetch_url(url: &str, dest: &std::path::Path) -> Result<(), std::io::Error> {
    let status = Command::new("curl")
        .args(["-fsSL", url, "-o"])
        .arg(dest)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("curl failed for {url}")))
    }
}

fn collect(dir: &Path, out: &mut Vec<Entity>) -> Result<(), std::io::Error> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
            let text = fs::read_to_string(&path)?;
            if let Ok(e) = serde_json::from_str::<Entity>(&text) {
                out.push(e);
            }
        }
    }
    Ok(())
}
