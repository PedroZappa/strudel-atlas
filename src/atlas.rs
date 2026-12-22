//! Local dataset loading for Strudel Atlas.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use thiserror::Error;

use crate::model::{Entity, EntityType, RelationshipRef, SourceRecord, VerificationStatus};
use crate::search::{SearchFilters, SearchResult, search_entities};

/// Errors that can occur while loading a local Atlas dataset.
#[derive(Debug, Error)]
pub enum AtlasError {
    /// No dataset directory exists at the requested path.
    #[error("dataset not found: {path}")]
    DatasetNotFound {
        /// Path that was checked.
        path: PathBuf,
    },
    /// Filesystem operation failed.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    /// JSON parsing or serialization failed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// The dataset manifest is malformed.
    #[error("invalid manifest: {message}")]
    InvalidManifest {
        /// Description of the manifest problem.
        message: String,
    },
}

/// A loaded, read-only Atlas dataset.
#[derive(Debug)]
pub struct Atlas {
    root: PathBuf,
    manifest: Value,
    sources: Vec<SourceRecord>,
    entities: BTreeMap<String, Entity>,
    alias_index: BTreeMap<String, Vec<String>>,
    domain_index: BTreeMap<String, Vec<String>>,
}

impl Atlas {
    /// Open a dataset from a repository root containing `data/` and `sources/`.
    ///
    /// # Errors
    ///
    /// Returns [`AtlasError::DatasetNotFound`] when `data/` is absent,
    /// [`AtlasError::Io`] when a required file cannot be read,
    /// [`AtlasError::Json`] when JSON is malformed or an entity fails model
    /// validation, and [`AtlasError::InvalidManifest`] when the manifest is not
    /// a JSON object.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, AtlasError> {
        let root = root.as_ref().to_path_buf();
        let data_root = root.join("data");
        let sources_path = root.join("sources").join("sources.json");
        let manifest_path = data_root.join("manifest.json");

        if !data_root.is_dir() {
            return Err(AtlasError::DatasetNotFound { path: root });
        }

        let manifest_text = fs::read_to_string(&manifest_path)?;
        let manifest: Value = serde_json::from_str(&manifest_text)?;
        if !manifest.is_object() {
            return Err(AtlasError::InvalidManifest {
                message: "manifest must be a JSON object".to_string(),
            });
        }

        let sources_text = fs::read_to_string(&sources_path)?;
        let sources: Vec<SourceRecord> = serde_json::from_str(&sources_text)?;

        let mut entities = Vec::new();
        let mut domain_index: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for file in collect_json_files(&data_root) {
            if file.file_name().and_then(|s| s.to_str()) == Some("manifest.json") {
                continue;
            }
            let text = fs::read_to_string(&file)?;
            let entity: Entity = serde_json::from_str(&text)?;
            let id = entity.id().to_string();
            // Domain is the first path component under data_root.
            if let Ok(relative) = file.strip_prefix(&data_root)
                && let Some(domain) = relative
                    .components()
                    .next()
                    .and_then(|c| c.as_os_str().to_str())
            {
                domain_index
                    .entry(domain.to_string())
                    .or_default()
                    .push(id.clone());
            }
            entities.push(entity);
        }

        Ok(Self::from_parts(
            root,
            manifest,
            sources,
            entities,
            domain_index,
        ))
    }

    /// Build an Atlas from entities that are already in memory.
    ///
    /// This is the entry point for consumers that embed a generated dataset
    /// instead of shipping a runtime `data/` directory. The root and manifest
    /// are empty, the source catalog is empty, and domain filtering is
    /// unavailable because no source directories exist to derive domains from.
    /// Entity, alias, relationship and search queries work normally.
    pub fn from_entities(entities: Vec<Entity>) -> Self {
        Self::from_parts(
            PathBuf::new(),
            Value::Object(Map::new()),
            Vec::new(),
            entities,
            BTreeMap::new(),
        )
    }

    /// Build an Atlas from a JSON array of canonical entity records.
    ///
    /// The expected shape is the one produced by `atlas export --format json`,
    /// committed as `generated/dataset.json`.
    ///
    /// # Errors
    ///
    /// Returns [`AtlasError::Json`] when the input is not a valid JSON array of
    /// canonical entity records.
    pub fn from_json(json: &str) -> Result<Self, AtlasError> {
        let entities: Vec<Entity> = serde_json::from_str(json)?;
        Ok(Self::from_entities(entities))
    }

    /// Build an in-memory Atlas with a source catalog and manifest.
    ///
    /// Accepts the JSON artifacts produced by `atlas export --format json`,
    /// `--format sources` and the committed `data/manifest.json`. Like
    /// [`Self::from_entities`], the instance has an empty root and no domain
    /// index, but source and manifest queries are populated.
    ///
    /// # Errors
    ///
    /// Returns [`AtlasError::Json`] when any of the three JSON inputs fails to
    /// deserialize into its expected shape.
    pub fn from_json_with_metadata(
        json: &str,
        sources_json: &str,
        manifest_json: &str,
    ) -> Result<Self, AtlasError> {
        let entities: Vec<Entity> = serde_json::from_str(json)?;
        let sources: Vec<SourceRecord> = serde_json::from_str(sources_json)?;
        let manifest: Value = serde_json::from_str(manifest_json)?;
        Ok(Self::from_parts(
            PathBuf::new(),
            manifest,
            sources,
            entities,
            BTreeMap::new(),
        ))
    }

    fn from_parts(
        root: PathBuf,
        manifest: Value,
        sources: Vec<SourceRecord>,
        entities: Vec<Entity>,
        domain_index: BTreeMap<String, Vec<String>>,
    ) -> Self {
        let mut by_id = BTreeMap::new();
        for entity in entities {
            by_id.insert(entity.id().to_string(), entity);
        }

        let mut alias_index: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (id, entity) in &by_id {
            for alias in &entity.common().aliases {
                alias_index
                    .entry(alias.clone())
                    .or_default()
                    .push(id.clone());
            }
        }

        Self {
            root,
            manifest,
            sources,
            entities: by_id,
            alias_index,
            domain_index,
        }
    }

    /// Repository root used to open this dataset.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Parsed manifest value.
    pub fn manifest(&self) -> &Value {
        &self.manifest
    }

    /// Source catalog.
    pub fn sources(&self) -> &[SourceRecord] {
        &self.sources
    }

    /// All entities keyed by canonical ID.
    pub fn entities(&self) -> &BTreeMap<String, Entity> {
        &self.entities
    }

    /// Look up one entity by canonical ID.
    pub fn get(&self, id: &str) -> Option<&Entity> {
        self.entities.get(id)
    }

    /// Resolve an alias to its first matching entity.
    pub fn resolve_alias(&self, alias: &str) -> Option<&Entity> {
        self.alias_index
            .get(alias)
            .and_then(|ids| ids.first())
            .and_then(|id| self.entities.get(id))
    }

    /// All entity IDs associated with an alias.
    pub fn alias_targets(&self, alias: &str) -> &[String] {
        self.alias_index
            .get(alias)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// The alias index.
    pub fn aliases(&self) -> &BTreeMap<String, Vec<String>> {
        &self.alias_index
    }

    /// Relationship references for an entity.
    pub fn relationships(&self, id: &str) -> Option<&[RelationshipRef]> {
        self.get(id)
            .map(|entity| entity.common().relationships.as_slice())
    }

    /// Resolved relationship targets for an entity.
    pub fn related(&self, id: &str) -> Vec<(&RelationshipRef, &Entity)> {
        self.get(id)
            .map(|entity| {
                entity
                    .common()
                    .relationships
                    .iter()
                    .filter_map(|rel| self.get(&rel.target).map(|target| (rel, target)))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Entities whose package owner matches the given package key.
    pub fn by_package(&self, package: &str) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|entity| entity.common().package.as_deref() == Some(package))
            .collect()
    }

    /// Entities containing the given category.
    pub fn by_category(&self, category: &str) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|entity| entity.common().categories.iter().any(|c| c == category))
            .collect()
    }

    /// Exact lookup by canonical ID.
    pub fn find_by_id(&self, id: &str) -> Option<&Entity> {
        self.get(id)
    }

    /// Filter entities by entity type.
    pub fn by_type(&self, entity_type: EntityType) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|entity| entity.common().entity_type == entity_type)
            .collect()
    }

    /// Filter entities containing the given tag.
    pub fn by_tag(&self, tag: &str) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|entity| entity.common().tags.iter().any(|t| t == tag))
            .collect()
    }

    /// Filter entities by verification status.
    pub fn by_verification(&self, status: VerificationStatus) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|entity| entity.common().verification == status)
            .collect()
    }

    /// Filter entities by manifest domain.
    pub fn by_domain(&self, domain: &str) -> Vec<&Entity> {
        self.domain_index
            .get(domain)
            .map(|ids| ids.iter().filter_map(|id| self.entities.get(id)).collect())
            .unwrap_or_default()
    }

    /// Filter entities by version string.
    pub fn by_version(&self, version: &str) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|entity| entity.common().version.as_deref() == Some(version))
            .collect()
    }

    /// Exact lookup by entity name.
    pub fn find_by_name(&self, name: &str) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|entity| entity.common().name == name)
            .collect()
    }

    /// Case-insensitive prefix search over IDs, names, and aliases.
    pub fn prefix_search(&self, prefix: &str) -> Vec<&Entity> {
        let needle = prefix.to_lowercase();
        self.entities
            .values()
            .filter(|entity| {
                let common = entity.common();
                common.id.as_str().to_lowercase().starts_with(&needle)
                    || common.name.to_lowercase().starts_with(&needle)
                    || common
                        .aliases
                        .iter()
                        .any(|alias| alias.to_lowercase().starts_with(&needle))
            })
            .collect()
    }

    /// Fuzzy search using Levenshtein distance (max 2) over IDs, names, and aliases.
    pub fn fuzzy_search(&self, query: &str) -> Vec<&Entity> {
        const MAX_DISTANCE: usize = 2;
        let needle = query.to_lowercase();
        self.entities
            .values()
            .filter(|entity| {
                let common = entity.common();
                levenshtein(&common.id.as_str().to_lowercase(), &needle) <= MAX_DISTANCE
                    || levenshtein(&common.name.to_lowercase(), &needle) <= MAX_DISTANCE
                    || common
                        .aliases
                        .iter()
                        .any(|alias| levenshtein(&alias.to_lowercase(), &needle) <= MAX_DISTANCE)
            })
            .collect()
    }

    /// Search entities using a deterministic ranked query.
    pub fn search(&self, query: &str, filters: &SearchFilters, limit: usize) -> Vec<SearchResult> {
        search_entities(self.entities.values(), query, filters, limit)
    }

    /// Number of loaded entities.
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Whether the dataset contains no entities.
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }
}

fn levenshtein(a: &str, b: &str) -> usize {
    if a.is_empty() {
        return b.chars().count();
    }
    if b.is_empty() {
        return a.chars().count();
    }
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0; b_chars.len() + 1];

    for (i, ca) in a.chars().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b_chars.iter().enumerate() {
            let cost = if ca == *cb { 0 } else { 1 };
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_chars.len()]
}

fn collect_json_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(collect_json_files(&path));
            } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
                files.push(path);
            }
        }
    }
    files
}
