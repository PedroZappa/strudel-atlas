//! Ingestion from the pinned Strudel live documentation extract.
//!
//! External text is treated as untrusted. This module derives structured facts
//! (names, aliases, parameters, return types) and bounded, sanitized upstream
//! prose and code examples from the pinned JSDoc artifact.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::Atlas;
use crate::export::entity_json;
use crate::model::{
    Entity, EntityCommon, EntityId, EntityType, Example, FunctionDetails, FunctionEntity,
    InvocationKind, MethodEntity, Parameter, RelationshipRef, RelationshipType, SourceId,
    SourceRef, VerificationStatus,
};
use crate::text::sanitize_text;

const ALLOWED_PACKAGES: &[&str] = &["core", "pattern", "tonal", "webaudio", "superdough", "draw"];
const EXCLUDED_NAMES: &[&str] = &["print"];
const EXCLUDED_TAGS: &[&str] = &["noautocomplete", "superdirtonly"];
const MAX_NAME: usize = 64;
const MAX_ALIASES: usize = 8;
const MAX_TAGS: usize = 6;
const MAX_PARAMS: usize = 8;
const MAX_EXAMPLES: usize = 4;
const MAX_TEXT: usize = 1200;

/// Failures that can occur while ingesting a pinned documentation artifact.
#[derive(Debug, Error)]
pub enum IngestionError {
    /// Filesystem operation failed.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    /// JSON parsing or serialization failed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// The input document is not a JSON array.
    #[error("input must be a JSON array")]
    NotAnArray,
    /// The supplied source identifier is invalid.
    #[error("invalid source id: {0}")]
    InvalidSource(String),
    /// Generated candidates did not pass validation.
    #[error("candidate validation failed: {}", .0.join("; "))]
    ValidationFailed(Vec<String>),
}

/// Result of promoting reviewed candidates into the canonical dataset.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PromotionReport {
    /// Number of candidate files considered.
    pub candidates: usize,
    /// Number of new entities written to the dataset.
    pub promoted: usize,
    /// Number of existing entities updated.
    pub updated: usize,
    /// Number of candidates skipped because they already existed.
    pub skipped_existing: usize,
    /// Number of candidate files removed after promotion.
    pub removed_candidate_files: usize,
}

/// Counts describing one ingestion run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct IngestReport {
    /// Number of entries in the pinned documentation array.
    pub input_entries: usize,
    /// Number of candidate entities produced.
    pub candidates: usize,
    /// Number of entries skipped as already present.
    pub skipped_existing: usize,
    /// Number of entries skipped as unsupported.
    pub skipped_unsupported: usize,
    /// Reasons for rejected entries.
    pub rejected: Vec<String>,
}

/// Candidates plus the report describing how they were produced.
#[derive(Debug)]
pub struct IngestResult {
    /// Summary of the ingestion run.
    pub report: IngestReport,
    /// Candidate entities produced by ingestion.
    pub candidates: Vec<Entity>,
}

/// Read a pinned live-docs JSON array and produce new candidate entities.
///
/// Entities already present in `atlas`, by canonical ID or alias, are skipped.
/// Existing records are never modified by ingestion.
///
/// # Errors
///
/// Returns [`IngestionError::Io`] when the input cannot be read,
/// [`IngestionError::Json`] when the input is not valid JSON,
/// [`IngestionError::NotAnArray`] when the root value is not an array,
/// [`IngestionError::InvalidSource`] when `source_id` is invalid, or
/// [`IngestionError::ValidationFailed`] when generated candidates fail checks.
pub fn ingest_live_docs(
    path: &Path,
    source_id: &str,
    atlas: &Atlas,
) -> Result<IngestResult, IngestionError> {
    let source = SourceId::new(source_id.to_string())
        .map_err(|error| IngestionError::InvalidSource(error.to_string()))?;
    let credit = source_credit(atlas, source_id);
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
        let description = plain_text(entry.get("description").and_then(Value::as_str))
            .unwrap_or_else(|| authored_description(name, entity_type, &package, &parameters));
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
            attribution: credit.clone(),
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
            examples: examples_of(entry),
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

/// Refresh existing live-docs entities from a newer pinned documentation array.
///
/// New entities are produced by the standard ingestion path, which skips IDs
/// and aliases already present. Existing live-docs records are cloned with
/// their stable IDs, descriptions, examples and constraints preserved, while
/// structured fields are rebuilt from the newer source. Both source IDs are
/// retained so provenance remains honest.
///
/// # Errors
///
/// Returns [`IngestionError`] for I/O failures, malformed JSON, a non-array
/// root value, an invalid `source_id`, or candidate validation failures.
pub fn ingest_live_docs_refresh(
    path: &Path,
    source_id: &str,
    atlas: &Atlas,
) -> Result<IngestResult, IngestionError> {
    let source = SourceId::new(source_id.to_string())
        .map_err(|error| IngestionError::InvalidSource(error.to_string()))?;
    let credit = source_credit(atlas, source_id);
    let mut result = ingest_live_docs(path, source_id, atlas)?;

    let text = fs::read_to_string(path)?;
    let value: Value = serde_json::from_str(&text)?;
    let entries = value.as_array().ok_or(IngestionError::NotAnArray)?;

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
    let existing: BTreeMap<String, Entity> = atlas
        .entities()
        .values()
        .filter(|entity| {
            entity
                .common()
                .sources
                .iter()
                .any(|item| item.source_id.as_str() == "official.live-docs")
        })
        .map(|entity| (entity.id().to_string(), entity.clone()))
        .collect();

    let mut taken_aliases: BTreeSet<String> = atlas.aliases().keys().cloned().collect();
    for entity in &result.candidates {
        for alias in &entity.common().aliases {
            taken_aliases.insert(alias.clone());
        }
    }

    for entry in entries {
        let Some(name) = entry.get("name").and_then(Value::as_str) else {
            continue;
        };
        if name.is_empty() || name.len() > MAX_NAME || EXCLUDED_NAMES.contains(&name) {
            continue;
        }
        let tags = tag_names(entry);
        if tags.iter().any(|tag| EXCLUDED_TAGS.contains(&tag.as_str())) {
            continue;
        }
        let Some(package) = package_of(entry) else {
            continue;
        };
        if !ALLOWED_PACKAGES.contains(&package.as_str()) {
            continue;
        }
        let id = format!(
            "{}.{}",
            if is_pattern_member(entry) {
                "method"
            } else {
                "function"
            },
            normalize_local_name(name)
        );
        let Some(previous) = existing.get(&id) else {
            continue;
        };
        let (mut common, mut details) = match previous {
            Entity::Function(entity) => (entity.common.clone(), entity.details.clone()),
            Entity::Method(entity) => (entity.common.clone(), entity.details.clone()),
            _ => continue,
        };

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
        common.description =
            plain_text(entry.get("description").and_then(Value::as_str)).or_else(|| {
                Some(authored_description(
                    name,
                    common.entity_type,
                    &package,
                    &parameters,
                ))
            });
        common.attribution = credit.clone();

        let mut available = taken_aliases.clone();
        for alias in &common.aliases {
            available.remove(alias);
        }
        common.aliases = aliases_of(entry, &available);
        if common.aliases.contains(&name.to_string()) {
            common.aliases.retain(|alias| alias != name);
        }
        for alias in &common.aliases {
            taken_aliases.insert(alias.clone());
        }

        common.categories = if tags.is_empty() {
            vec!["api".to_string()]
        } else {
            tags.iter().take(MAX_TAGS).cloned().collect()
        };
        common.tags = tags.into_iter().take(MAX_TAGS).collect();
        common.package = if known_packages.contains(&package) {
            Some(package.clone())
        } else {
            None
        };
        common.sources.retain(|item| item.source_id != source);
        common.sources.push(SourceRef {
            source_id: source.clone(),
        });
        common
            .relationships
            .retain(|item| item.relation != RelationshipType::BelongsToPackage);
        if known_packages.contains(&package) {
            common.relationships.push(RelationshipRef {
                relation: RelationshipType::BelongsToPackage,
                target: format!("package.{package}"),
            });
        }

        details.signature = Some(signature);
        details.parameters = parameters;
        details.returns = return_types(entry);
        details.examples = examples_of(entry);

        let refreshed = if common.entity_type == EntityType::Method {
            Entity::Method(MethodEntity { common, details })
        } else {
            Entity::Function(FunctionEntity { common, details })
        };
        result.candidates.push(refreshed);
    }

    result.report.candidates = result.candidates.len();
    Ok(result)
}

/// Write candidates to `<out>/<domain>/<id>.json` without touching `data/`.
///
/// Existing candidate files are skipped unless `overwrite` is true.
///
/// # Errors
///
/// Returns [`IngestionError::Io`] when candidate files or directories cannot be
/// created or written, or [`IngestionError::Json`] when serialization fails.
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
        if let Ok(meta) = fs::symlink_metadata(&path)
            && meta.file_type().is_symlink()
        {
            return Err(IngestionError::Io(std::io::Error::other(format!(
                "symlink not allowed at candidate path: {}",
                path.display()
            ))));
        }
        let mut options = OpenOptions::new();
        options.write(true);
        if overwrite {
            options.create(true).truncate(true);
        } else {
            options.create_new(true);
        }
        match options.open(&path) {
            Ok(mut file) => {
                writeln!(file, "{}", entity_json(entity)?)?;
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

fn source_credit(atlas: &Atlas, source_id: &str) -> Option<String> {
    let record = atlas
        .sources()
        .iter()
        .find(|item| item.source_id.as_str() == source_id)?;
    let mut parts = vec![record.name.clone()];
    if let Some(url) = &record.url
        && !url.is_empty()
    {
        parts.push(url.clone());
    }
    if let Some(license) = &record.license {
        parts.push(license.clone());
    }
    if let Some(attribution) = &record.attribution
        && !attribution.is_empty()
    {
        parts.push(attribution.clone());
    }
    Some(parts.join(" — "))
}

fn plain_text(value: Option<&str>) -> Option<String> {
    let raw = value?;
    if raw.trim().is_empty() {
        return None;
    }
    let mut out = String::new();
    let mut chars = raw.chars().peekable();
    let mut in_tag = false;
    while let Some(character) = chars.next() {
        if character == '<' {
            in_tag = true;
            continue;
        }
        if character == '>' {
            in_tag = false;
            out.push(' ');
            continue;
        }
        if in_tag {
            continue;
        }
        if character == '&' {
            let mut entity = String::new();
            while let Some(&next) = chars.peek() {
                if next == ';' || entity.len() >= 12 {
                    break;
                }
                entity.push(chars.next().unwrap_or(next));
            }
            if chars.peek() == Some(&';') {
                chars.next();
            }
            match decode_entity(&entity) {
                Some(decoded) => out.push(decoded),
                None => {
                    out.push('&');
                    out.push_str(&entity);
                    out.push(';');
                }
            }
        } else {
            out.push(character);
        }
    }
    let collapsed = sanitize_text(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let bounded: String = collapsed.chars().take(MAX_TEXT).collect();
    (!bounded.is_empty()).then_some(bounded)
}

fn decode_entity(entity: &str) -> Option<char> {
    match entity {
        "quot" => Some('"'),
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "apos" | "#39" => Some('\''),
        "nbsp" => Some(' '),
        "hellip" => Some('…'),
        "mdash" => Some('—'),
        "ndash" => Some('–'),
        other => {
            if let Some(hex) = other
                .strip_prefix("#x")
                .or_else(|| other.strip_prefix("#X"))
            {
                u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
            } else {
                other
                    .strip_prefix('#')
                    .and_then(|digits| digits.parse::<u32>().ok())
                    .and_then(char::from_u32)
            }
        }
    }
}

fn examples_of(entry: &Value) -> Vec<Example> {
    entry
        .get("examples")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .take(MAX_EXAMPLES)
                .filter_map(Value::as_str)
                .map(|code| Example {
                    name: None,
                    code: sanitize_text(code).chars().take(MAX_TEXT).collect(),
                    description: None,
                    verification: Some(VerificationStatus::DocumentationDerived),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn authored_description(
    name: &str,
    entity_type: EntityType,
    package: &str,
    parameters: &[Parameter],
) -> String {
    format!(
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
    )
}

pub(crate) fn domain_for(entity: &Entity) -> &'static str {
    match entity.common().entity_type {
        EntityType::Function => "functions",
        EntityType::Method => "methods",
        EntityType::MiniNotationOperator | EntityType::MiniNotationConstruct => "mini-notation",
        EntityType::Concept
        | EntityType::Tutorial
        | EntityType::Technique
        | EntityType::Workflow
        | EntityType::SyntaxConstruct
        | EntityType::Operator
        | EntityType::Parameter
        | EntityType::Type
        | EntityType::Expression
        | EntityType::LanguageFeature
        | EntityType::PatternOperation
        | EntityType::PatternTransformation
        | EntityType::TimingConstruct
        | EntityType::ConditionalConstruct => "concepts",
        EntityType::Package | EntityType::Module | EntityType::OutputBackend => "packages",
        EntityType::Protocol | EntityType::Integration => "protocols",
        EntityType::Effect | EntityType::Filter | EntityType::Envelope | EntityType::Modulator => {
            "effects"
        }
        EntityType::Synthesizer | EntityType::Oscillator | EntityType::Instrument => "synthesis",
        EntityType::Sample | EntityType::SampleBank => "samples",
        EntityType::Note
        | EntityType::Scale
        | EntityType::Chord
        | EntityType::Interval
        | EntityType::Voicing
        | EntityType::TuningSystem => "tonal",
        EntityType::Recipe => "recipes",
        EntityType::Example => "examples",
    }
}

/// Promote validated candidates into `data_root`.
///
/// With `apply = false` this is a dry run: nothing is written or removed.
/// With `apply = true`, an existing canonical file is overwritten only when the
/// candidate content differs from the loaded canonical entity — the explicit
/// update path. Identical records are skipped. Successfully
/// promoted candidate files are removed so no duplicate knowledge remains.
///
/// # Errors
///
/// Returns [`IngestionError::Io`] for filesystem failures,
/// [`IngestionError::Json`] for serialization failures, or
/// [`IngestionError::ValidationFailed`] when candidate validation reports errors.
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

    let candidates = super::load_candidate_files(candidates_root)?;
    let mut report = PromotionReport {
        candidates: candidates.len(),
        ..Default::default()
    };
    let mut removed_sources = Vec::new();

    let same_root = atlas.root().as_os_str().is_empty() || data_root == atlas.root().join("data");

    for (entity, source_path) in &candidates {
        let dir = data_root.join(domain_for(entity));
        let path = dir.join(format!("{}.json", entity.id()));
        let canonical = atlas.get(entity.id());
        if same_root && canonical.is_some() && !path.exists() {
            return Err(IngestionError::ValidationFailed(vec![format!(
                "domain mismatch: {} exists in the canonical dataset but not at {}",
                entity.id(),
                path.display()
            )]));
        }
        let is_update = canonical.is_some_and(|canonical| {
            serde_json::to_value(canonical).ok() != serde_json::to_value(entity).ok()
        });
        if path.exists() && !is_update {
            report.skipped_existing += 1;
            continue;
        }
        if apply {
            if let Ok(meta) = fs::symlink_metadata(&path)
                && meta.file_type().is_symlink()
            {
                return Err(IngestionError::Io(std::io::Error::other(format!(
                    "symlink not allowed at canonical path: {}",
                    path.display()
                ))));
            }
            fs::create_dir_all(&dir)?;
            let temporary = dir.join(format!(".{}.tmp-{}.json", entity.id(), std::process::id()));
            let result = (|| -> Result<(), IngestionError> {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&temporary)?;
                writeln!(file, "{}", entity_json(entity)?)?;
                file.sync_all()?;
                fs::rename(&temporary, &path)?;
                Ok(())
            })();
            if let Err(error) = result {
                let _ = fs::remove_file(&temporary);
                return Err(error);
            }
            removed_sources.push(source_path.clone());
        }
        if is_update {
            report.updated += 1;
        } else {
            report.promoted += 1;
        }
    }

    if apply {
        for path in removed_sources {
            fs::remove_file(&path)?;
            report.removed_candidate_files += 1;
        }
    }

    Ok(report)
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
            description: plain_text(param.get("description").and_then(Value::as_str)),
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
