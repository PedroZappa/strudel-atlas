//! Ingestion helpers for candidate data.

use std::fs;
use std::path::Path;

use crate::model::Entity;

/// Load candidate entities from a directory (mirrors Atlas loader).
pub fn load_candidates(root: &Path) -> Result<Vec<Entity>, std::io::Error> {
    let mut out = Vec::new();
    collect(root, &mut out)?;
    Ok(out)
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
EOF
echo done