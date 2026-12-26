//! Ingestion helpers for candidate data.

mod guides;
mod live_docs;

pub use guides::{GuidePage, GuideSnapshot, ingest_guides};
pub use live_docs::{
    IngestReport, IngestResult, IngestionError, PromotionReport, ingest_live_docs,
    ingest_live_docs_refresh, promote_candidates, write_candidates,
};

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::Atlas;
use crate::model::Entity;

/// Result of checking candidate files against the canonical dataset.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CandidateValidation {
    /// Number of candidate entities loaded.
    pub candidates: usize,
    /// Validation errors found in the candidate set.
    pub errors: Vec<String>,
}

/// Load candidate entities from a directory (mirrors Atlas loader).
///
/// Unparseable files and symlinks are reported as errors rather than silently
/// discarded.
///
/// # Errors
///
/// Returns [`std::io::Error`] when the directory or a candidate file cannot be
/// read, is a symlink, or fails to deserialize into a canonical entity.
pub fn load_candidates(root: &Path) -> Result<Vec<Entity>, std::io::Error> {
    Ok(load_candidate_files(root)?
        .into_iter()
        .map(|(entity, _)| entity)
        .collect())
}

/// Load candidate entities together with their source file paths.
///
/// Symlinked files or directories, excessive nesting and JSON that fails
/// canonical entity deserialization are reported as errors.
///
/// # Errors
///
/// Returns [`std::io::Error`] for filesystem, symlink or deserialization
/// failures.
pub fn load_candidate_files(root: &Path) -> Result<Vec<(Entity, PathBuf)>, std::io::Error> {
    let mut out = Vec::new();
    collect(root, &mut out, 0)?;
    Ok(out)
}

/// Normalize a raw JSON value into a canonical entity.
///
/// # Errors
///
/// Returns the deserialization error message when the value does not match a
/// canonical entity record.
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

/// Validate candidate files without promoting them into `data/`.
///
/// Checks duplicate IDs, alias collisions, unknown sources and packages, and
/// unresolved relationship targets. Candidates that fail to deserialize are
/// reported by the loader's count discrepancy, not silently promoted.
///
/// # Errors
///
/// Returns [`std::io::Error`] when the candidate directory or its files cannot
/// be read.
pub fn validate_candidates(
    root: &Path,
    atlas: &Atlas,
) -> Result<CandidateValidation, std::io::Error> {
    let candidates: Vec<Entity> = load_candidate_files(root)?
        .into_iter()
        .map(|(entity, _)| entity)
        .collect();
    let mut report = CandidateValidation {
        candidates: candidates.len(),
        errors: Vec::new(),
    };

    for id in detect_duplicates(&candidates) {
        report.errors.push(format!("duplicate id: {id}"));
    }

    let mut ids = BTreeSet::new();
    let mut aliases: BTreeMap<String, String> = BTreeMap::new();
    for entity in &candidates {
        let id = entity.id().to_string();
        ids.insert(id.clone());

        for alias in &entity.common().aliases {
            if let Some(owner) = aliases.get(alias) {
                report
                    .errors
                    .push(format!("alias collision '{alias}': {owner} and {id}"));
            } else {
                aliases.insert(alias.clone(), id.clone());
            }
            let self_owned = atlas
                .get(&id)
                .is_some_and(|entity| entity.common().aliases.contains(alias));
            if !self_owned && atlas.resolve_alias(alias).is_some() {
                report.errors.push(format!(
                    "alias conflicts with canonical data: '{alias}' (in {id})"
                ));
            }
        }

        if let Some(package) = &entity.common().package
            && atlas.get(&format!("package.{package}")).is_none()
        {
            report
                .errors
                .push(format!("unknown package owner '{package}' in {id}"));
        }

        for source in &entity.common().sources {
            if !atlas
                .sources()
                .iter()
                .any(|record| record.source_id.as_str() == source.source_id.as_str())
            {
                report
                    .errors
                    .push(format!("unknown source_id '{}' in {id}", source.source_id));
            }
        }
    }

    for entity in &candidates {
        for relationship in &entity.common().relationships {
            if !ids.contains(&relationship.target) && atlas.get(&relationship.target).is_none() {
                report.errors.push(format!(
                    "unresolved relationship target '{}' in {}",
                    relationship.target,
                    entity.id()
                ));
            }
        }
    }

    Ok(report)
}

/// Fetch an HTTPS URL to a destination file using the system `curl`.
///
/// Only `https://` URLs are accepted, the URL is passed after `--` so it cannot
/// be interpreted as a curl option, and transfer time/size are bounded.
///
/// # Errors
///
/// Returns [`std::io::Error`] for invalid URLs or when `curl` cannot be spawned
/// or exits unsuccessfully.
pub fn fetch_url(url: &str, dest: &std::path::Path) -> Result<(), std::io::Error> {
    if !url.starts_with("https://") || url.starts_with("https://-") {
        return Err(std::io::Error::other(format!("invalid HTTPS URL: {url}")));
    }
    let status = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "60",
            "--max-filesize",
            "50000000",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "-o",
        ])
        .arg(dest)
        .args(["--", url])
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("curl failed for {url}")))
    }
}

const MAX_CANDIDATE_DEPTH: usize = 8;

fn collect(
    dir: &Path,
    out: &mut Vec<(Entity, PathBuf)>,
    depth: usize,
) -> Result<(), std::io::Error> {
    if depth > MAX_CANDIDATE_DEPTH {
        return Err(std::io::Error::other(format!(
            "candidate directory nesting exceeds {MAX_CANDIDATE_DEPTH}: {}",
            dir.display()
        )));
    }
    let metadata = match fs::symlink_metadata(dir) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_symlink() {
        return Err(std::io::Error::other(format!(
            "symlink not allowed in candidates: {}",
            dir.display()
        )));
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            return Err(std::io::Error::other(format!(
                "symlink not allowed in candidates: {}",
                path.display()
            )));
        }
        if meta.is_dir() {
            collect(&path, out, depth + 1)?;
        } else if meta.is_file() && path.extension().and_then(|s| s.to_str()) == Some("json") {
            let text = fs::read_to_string(&path)?;
            let entity: Entity = serde_json::from_str(&text)
                .map_err(|error| std::io::Error::other(format!("{}: {error}", path.display())))?;
            out.push((entity, path));
        }
    }
    Ok(())
}
