//! Upstream maintenance helpers: dataset comparison and change reporting.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

#[derive(Debug, Clone)]
pub struct EntityChange {
    pub id: String,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Removed,
    Modified,
}

#[derive(Debug, Clone, Default)]
pub struct ChangeReport {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub modified: Vec<String>,
}

impl ChangeReport {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.modified.is_empty()
    }
}

/// Load canonical records from a dataset directory, keyed by entity ID.
fn load_records(dir: &Path) -> Result<BTreeMap<String, Value>, std::io::Error> {
    let mut records = BTreeMap::new();
    collect(dir, &mut records)?;
    Ok(records)
}

fn collect(dir: &Path, records: &mut BTreeMap<String, Value>) -> Result<(), std::io::Error> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect(&path, records)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("json")
            && path.file_name().and_then(|s| s.to_str()) != Some("manifest.json")
        {
            let text = fs::read_to_string(&path)?;
            if let Ok(value) = serde_json::from_str::<Value>(&text)
                && let Some(id) = value.get("id").and_then(Value::as_str)
            {
                records.insert(id.to_string(), value);
            }
        }
    }
    Ok(())
}

/// Compare two dataset directories and report added, removed and modified IDs.
///
/// Modification is determined by comparing the canonical JSON value of records
/// with the same ID, so formatting-only differences are ignored.
pub fn compare_datasets(old_dir: &Path, new_dir: &Path) -> ChangeReport {
    let old = load_records(old_dir).unwrap_or_default();
    let new = load_records(new_dir).unwrap_or_default();

    let mut report = ChangeReport::default();
    for (id, value) in &new {
        match old.get(id) {
            None => report.added.push(id.clone()),
            Some(previous) if previous != value => report.modified.push(id.clone()),
            Some(_) => {}
        }
    }
    for id in old.keys() {
        if !new.contains_key(id) {
            report.removed.push(id.clone());
        }
    }
    report
}

/// Generate a human-readable change report.
pub fn render_report(report: &ChangeReport) -> String {
    let mut out = String::new();
    out.push_str("# Change report\n\n");
    out.push_str(&format!("Added: {}\n", report.added.len()));
    for id in &report.added {
        out.push_str(&format!("  + {}\n", id));
    }
    out.push_str(&format!("Removed: {}\n", report.removed.len()));
    for id in &report.removed {
        out.push_str(&format!("  - {}\n", id));
    }
    out.push_str(&format!("Modified: {}\n", report.modified.len()));
    for id in &report.modified {
        out.push_str(&format!("  ~ {}\n", id));
    }
    out
}
