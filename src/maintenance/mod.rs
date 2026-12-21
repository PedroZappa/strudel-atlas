//! Upstream maintenance helpers: dataset comparison and change reporting.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::model::Entity;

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

/// Load entity IDs from a dataset directory (data/ root).
fn load_ids(dir: &Path) -> Result<BTreeSet<String>, std::io::Error> {
    let mut ids = BTreeSet::new();
    collect(dir, &mut ids)?;
    Ok(ids)
}

fn collect(dir: &Path, ids: &mut BTreeSet<String>) -> Result<(), std::io::Error> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect(&path, ids)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("json")
            && path.file_name().and_then(|s| s.to_str()) != Some("manifest.json")
        {
            let text = fs::read_to_string(&path)?;
            if let Ok(e) = serde_json::from_str::<Entity>(&text) {
                ids.insert(e.id().to_string());
            }
        }
    }
    Ok(())
}

/// Compare two dataset directories and report added/removed IDs.
pub fn compare_datasets(old_dir: &Path, new_dir: &Path) -> ChangeReport {
    let old_ids = load_ids(old_dir).unwrap_or_default();
    let new_ids = load_ids(new_dir).unwrap_or_default();

    let mut report = ChangeReport::default();
    for id in &new_ids {
        if !old_ids.contains(id) {
            report.added.push(id.clone());
        }
    }
    for id in &old_ids {
        if !new_ids.contains(id) {
            report.removed.push(id.clone());
        }
    }
    // Modified: present in both but content differs.
    // Compare file content by id is complex; report none here (content hash comparison deferred).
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
