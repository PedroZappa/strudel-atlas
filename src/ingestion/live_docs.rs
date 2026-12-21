//! Ingestion from the pinned Strudel live documentation extract.
//!
//! External text is treated as untrusted. This module derives original Atlas
//! descriptions and structured facts (names, aliases, parameters, return
//! types) from the pinned JSDoc artifact. Upstream prose and code examples are
//! deliberately not copied into candidates.

use std::collections::{BTreeSet, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::Atlas;
use crate::export::entity_json;
use crate::model::{
    Entity, EntityCommon, EntityId, EntityType, FunctionDetails, FunctionEntity, InvocationKind,
    MethodEntity, Parameter, RelationshipRef, RelationshipType, SourceId, SourceRef,
    VerificationStatus,
};

const ALLOWED_PACKAGES: &[&str] = &["core", "pattern", "tonal", "webaudio", "superdough", "draw"];
const EXCLUDED_NAMES: &[&str] = &["print"];
const EXCLUDED_TAGS: &[&str] = &["noautocomplete", "superdirtonly"];
const MAX_NAME: usize = 64;
const MAX_ALIASES: usize = 8;
const MAX_TAGS: usize = 6;
const MAX_PARAMS: usize = 8;

/// Failures that can occur while ingesting a pinned documentation artifact.
#[derive(Debug, Error)]
pub enum IngestionError {
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("input must be a JSON array")]
    NotAnArray,
    #[error("invalid source id: {0}")]
    InvalidSource(String),
    #[error("candidate validation failed: {}", .0.join("; "))]
    ValidationFailed(Vec<String>),
}

/// Result of promoting reviewed candidates into the canonical dataset.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PromotionReport {
    pub candidates: usize,
    pub promoted: usize,
    pub skipped_existing: usize,
    pub removed_candidate_files: usize,
}

/// Counts describing one ingestion run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct IngestReport {
    pub input_entries: usize,
    pub candidates: usize,
    pub skipped_existing: usize,
    pub skipped_unsupported: usize,
    pub rejected: Vec<String>,
}

/// Candidates plus the report describing how they were produced.
#[derive(Debug)]
pub struct IngestResult {
    pub report: IngestReport,
    pub candidates: Vec<Entity>,
}

/// Read a pinned live-docs JSON array and produce new candidate entities.
///
/// Entities already present in `atlas`, by canonical ID or alias, are skipped.
/// Existing records are never modified by ingestion.
pub fn ingest_live_docs(
    path: &Path,
    source_id: &str,
    atlas: &Atlas,
) -> Result<IngestResult, IngestionError> {
    let source = SourceId::new(source_id.to_string())
        .map_err(|error| IngestionError::InvalidSource(error.to_string()))?;
    let text = fs::read_to_string(path)?;
    let value: Value = serde_json::from_str(&text)?;
    let entries = value.as_array().ok_or(IngestionError::NotAnArray)?;

    let existing_ids: BTreeSet<String> = atlas.entities().keys().cloned().collect();
    let existing_aliases: BTreeSet<String> = atlas.aliases().keys().cloned().collect();
    let mut seen_aliases: BTreeSet<String> = existing_aliases.clone();
    let known_packages: BTreeSet<String> = atlas
        .by_type(EntityType::Package)
        .into_iter()
        .map(|entity| {
            entity
                .id()
                .strip_prefix("package.")
                .unwrap_or(entity.id())
                .to_string()
        })
        .collect();

    let mut report = IngestReport {
        input_entries: entries.len(),
        ..Default::default()
    };
    let mut candidates = Vec::new();
    let mut seen_ids: HashSet<String> = HashSet::new();

    for entry in entries {
        let Some(name) = entry.get("name").and_then(Value::as_str) else {
            report.skipped_unsupported += 1;
            continue;
        };
        if name.is_empty() || name.len() > MAX_NAME || EXCLUDED_NAMES.contains(&name) {
            report.skipped_unsupported += 1;
            continue;
        }

        let tags = tag_names(entry);
        if tags.iter().any(|tag| EXCLUDED_TAGS.contains(&tag.as_str())) {
            report.skipped_unsupported += 1;
            continue;
        }
        let Some(package) = package_of(entry) else {
            report.skipped_unsupported += 1;
            continue;
        };
        if !ALLOWED_PACKAGES.contains(&package.as_str()) {
            report.skipped_unsupported += 1;
            continue;
        }

        let entity_type = if is_pattern_member(entry) {
            EntityType::Method
        } else {
            EntityType::Function
        };
        let prefix = if entity_type == EntityType::Method {
            "method"
        } else {
            "function"
        };
        let id = format!("{prefix}.{}", normalize_local_name(name));
        let parsed_id = match EntityId::new(id.clone()) {
            Ok(id) => id,
            Err(error) => {
                report.rejected.push(format!("{name}: {error}"));
                continue;
            }
        };
        if let Err(error) = EntityId::validate_with_type(parsed_id.as_str(), entity_type) {
            report.rejected.push(format!("{name}: {error}"));
            continue;
        }
        if existing_ids.contains(&id)
            || existing_aliases.contains(name)
            || !seen_ids.insert(id.clone())
        {
            report.skipped_existing += 1;
            continue;
        }

        let parameters = parameters_of(entry);
        let signature = format!(
            "{}({})",
            name,
            parameters
                .iter()
                .map(|parameter| parameter.name.clone())
                .collect::<Vec<_>>()
                .join(", ")
        );
        let returns = return_types(entry);
        let description = format!(
            "Strudel {} `{}` from the {} package{}.",
            if entity_type == EntityType::Method {
                "pattern method"
            } else {
                "function"
            },
            name,
            package,
            if parameters.is_empty() {
                ""
            } else {
                " with documented parameters"
            }
        );
        let mut aliases = aliases_of(entry, &seen_aliases);
        if aliases.contains(&name.to_string()) {
            aliases.retain(|alias| alias != name);
        }
        for alias in &aliases {
            seen_aliases.insert(alias.clone());
        }
        let relationships = if known_packages.contains(&package) {
            vec![RelationshipRef {
                relation: RelationshipType::BelongsToPackage,
                target: format!("package.{package}"),
            }]
        } else {
            Vec::new()
        };

        let common = EntityCommon {
            id: parsed_id,
            entity_type,
            name: name.to_string(),
            description: Some(description),
            aliases,
            categories: if tags.is_empty() {
                vec!["api".to_string()]
            } else {
                tags.iter().take(MAX_TAGS).cloned().collect()
            },
            tags: tags.into_iter().take(MAX_TAGS).collect(),
            package: if known_packages.contains(&package) {
                Some(package)
            } else {
                None
            },
            sources: vec![SourceRef {
                source_id: source.clone(),
            }],
            relationships,
            verification: VerificationStatus::DocumentationDerived,
            version: None,
            version_metadata: Default::default(),
            schema_version: "1".to_string(),
        };
        let details = FunctionDetails {
            invocation: if entity_type == EntityType::Method {
                InvocationKind::PatternMethod
            } else {
                InvocationKind::GlobalFunction
            },
            signature: Some(signature),
            parameters,
            returns,
            constraints: Vec::new(),
            examples: Vec::new(),
        };

        let entity = if entity_type == EntityType::Method {
            Entity::Method(MethodEntity { common, details })
        } else {
            Entity::Function(FunctionEntity { common, details })
        };
        candidates.push(entity);
    }

    report.candidates = candidates.len();
    Ok(IngestResult { report, candidates })
}

/// Write candidates to `<out>/<domain>/<id>.json` without touching `data/`.
///
/// Existing candidate files are skipped unless `overwrite` is true.
pub fn write_candidates(
    candidates: &[Entity],
    out_root: &Path,
    overwrite: bool,
) -> Result<(usize, usize), IngestionError> {
    let mut written = 0;
    let mut skipped = 0;
    for entity in candidates {
        let dir = out_root.join(domain_for(entity));
        fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}.json", entity.id()));
        let mut options = OpenOptions::new();
        options.write(true);
        if overwrite {
            options.create(true).truncate(true);
        } else {
            options.create_new(true);
        }
        match options.open(&path) {
            Ok(mut file) => {
                writeln!(file, "{}", entity_json(entity))?;
                written += 1;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                skipped += 1;
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok((written, skipped))
}

pub(crate) fn domain_for(entity: &Entity) -> &'static str {
    match entity.common().entity_type {
        EntityType::Function => "functions",
        EntityType::Method => "methods",
        EntityType::MiniNotationOperator | EntityType::MiniNotationConstruct => "mini-notation",
        _ => "other",
    }
}

/// Promote validated candidates into `data_root`.
///
/// With `apply = false` this is a dry run: nothing is written or removed.
/// With `apply = true`, existing canonical files are never overwritten, and
/// successfully promoted candidate files are removed so no duplicate knowledge
/// remains under `candidates/`.
pub fn promote_candidates(
    candidates_root: &Path,
    data_root: &Path,
    atlas: &Atlas,
    apply: bool,
) -> Result<PromotionReport, IngestionError> {
    let validation = super::validate_candidates(candidates_root, atlas)?;
    if !validation.errors.is_empty() {
        return Err(IngestionError::ValidationFailed(validation.errors));
    }

    let candidates = super::load_candidates(candidates_root)?;
    let mut report = PromotionReport {
        candidates: candidates.len(),
        ..Default::default()
    };

    for entity in &candidates {
        let dir = data_root.join(domain_for(entity));
        let path = dir.join(format!("{}.json", entity.id()));
        if path.exists() {
            report.skipped_existing += 1;
            continue;
        }
        if apply {
            fs::create_dir_all(&dir)?;
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;
            writeln!(file, "{}", entity_json(entity))?;
        }
        report.promoted += 1;
    }

    if apply {
        for path in candidate_files(candidates_root)? {
            fs::remove_file(path)?;
            report.removed_candidate_files += 1;
        }
    }

    Ok(report)
}

fn candidate_files(root: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut out = Vec::new();
    if !root.exists() {
        return Ok(out);
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            out.extend(candidate_files(&path)?);
        } else if path.extension().and_then(|value| value.to_str()) == Some("json") {
            out.push(path);
        }
    }
    Ok(out)
}

fn normalize_local_name(name: &str) -> String {
    let mut out = String::new();
    for character in name.chars() {
        if character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-' {
            out.push(character);
        } else if character.is_ascii_uppercase() {
            out.push(character.to_ascii_lowercase());
        } else {
            out.push('-');
        }
    }
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    out.trim_matches('-').to_string()
}

fn package_of(entry: &Value) -> Option<String> {
    let parts: Vec<&str> = entry
        .get("meta")
        .and_then(|meta| meta.get("path"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .split('/')
        .collect();
    let index = parts.iter().position(|part| *part == "packages")?;
    parts.get(index + 1).map(|package| (*package).to_string())
}

fn is_pattern_member(entry: &Value) -> bool {
    entry
        .get("scope")
        .and_then(Value::as_str)
        .is_some_and(|scope| scope == "instance")
        || entry
            .get("memberof")
            .and_then(Value::as_str)
            .is_some_and(|owner| owner == "Pattern")
}

fn tag_names(entry: &Value) -> Vec<String> {
    let Some(tags) = entry.get("tags").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for tag in tags {
        let value = if let Some(value) = tag.as_str() {
            value
        } else {
            tag.get("title").and_then(Value::as_str).unwrap_or_default()
        };
        let normalized = value.trim().to_ascii_lowercase();
        if !normalized.is_empty() && !out.contains(&normalized) {
            out.push(normalized);
        }
    }
    out
}

fn aliases_of(entry: &Value, existing: &BTreeSet<String>) -> Vec<String> {
    let Some(synonyms) = entry.get("synonyms").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for synonym in synonyms {
        if let Some(value) = synonym.as_str() {
            if value.is_empty()
                || value.len() > MAX_NAME
                || existing.contains(value)
                || out.contains(&value.to_string())
            {
                continue;
            }
            out.push(value.to_string());
            if out.len() == MAX_ALIASES {
                break;
            }
        }
    }
    out
}

fn type_names(value: Option<&Value>) -> String {
    value
        .and_then(|value| value.get("names"))
        .and_then(Value::as_array)
        .map(|names| {
            names
                .iter()
                .filter_map(Value::as_str)
                .take(2)
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .unwrap_or_else(|| "any".to_string())
}

fn parameters_of(entry: &Value) -> Vec<Parameter> {
    let Some(params) = entry.get("params").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for param in params.iter().take(MAX_PARAMS) {
        let Some(name) = param.get("name").and_then(Value::as_str) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let optional = param
            .get("optional")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let parameter_type = type_names(param.get("type"));
        out.push(Parameter {
            name: name.to_string(),
            description: Some(format!("`{name}` accepts {parameter_type}.")),
            parameter_type,
            required: !optional,
            default: param.get("defaultvalue").cloned(),
            pattern_compatible: None,
            units: None,
            examples: Vec::new(),
        });
    }
    out
}

fn return_types(entry: &Value) -> Option<String> {
    entry
        .get("returns")
        .and_then(Value::as_array)
        .and_then(|returns| returns.first())
        .map(|first| type_names(first.get("type")))
}
