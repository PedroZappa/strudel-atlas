use std::{error::Error, fmt};

use serde::{Deserialize, Deserializer, Serialize};

use super::common::deserialize_required_option;
use super::id::{EntityId, EntityIdError};

/// Stable source identifier.
///
/// Source IDs use the same lowercase dot-separated syntax as canonical entity
/// IDs, but do not carry an entity-type prefix. Their catalog entry defines
/// the source metadata.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct SourceId(String);

/// Failure when wrapping an invalid source identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceIdError(EntityIdError);

impl SourceIdError {
    /// Stable code suitable for structured validation reports.
    pub fn code(&self) -> &'static str {
        self.0.code()
    }
}

impl fmt::Display for SourceIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid source ID: {}", self.0)
    }
}

impl Error for SourceIdError {}

impl SourceId {
    /// Validate and wrap a source identifier.
    ///
    /// # Errors
    ///
    /// Returns [`SourceIdError`] when the identifier fails canonical ID syntax
    /// validation.
    pub fn new(id: impl Into<String>) -> Result<Self, SourceIdError> {
        let id = id.into();
        EntityId::new(id.clone()).map_err(SourceIdError)?;
        Ok(Self(id))
    }

    /// Borrow the canonical string representation.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for SourceId {
    type Error = SourceIdError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for SourceId {
    type Error = SourceIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl fmt::Display for SourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for SourceId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

/// Provenance category for a source reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    /// Official Strudel reference documentation.
    OfficialReference,
    /// Official tutorial.
    OfficialTutorial,
    /// Official workshop material.
    OfficialWorkshop,
    /// Upstream source code.
    UpstreamSourceCode,
    /// Package manifest or metadata.
    PackageManifest,
    /// Official source repository.
    OfficialRepository,
    /// Community-authored documentation.
    CommunityDocumentation,
    /// Third-party documentation.
    ThirdPartyDocumentation,
    /// Atlas-authored explanation.
    ProjectAuthoredExplanation,
}

/// Lightweight reference from an entity to a catalog source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRef {
    /// Identifier of the entry in the source catalog.
    pub source_id: SourceId,
}

/// Optional retrieval details for a catalog source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetrievalInfo {
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Retrieval date, or null when unknown.
    pub retrieved_at: Option<String>,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Retrieval method, or null when unknown.
    pub method: Option<String>,
}

/// Full source record stored in the source catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRecord {
    /// Stable source identifier.
    pub source_id: SourceId,
    /// Human-readable source name.
    pub name: String,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Source URL, or null when unavailable.
    pub url: Option<String>,
    /// Provenance category of the source.
    pub source_type: SourceType,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Publishing project or organization, or null.
    pub publisher_or_project: Option<String>,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Upstream npm package, or null.
    pub upstream_package: Option<String>,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Upstream package version, or null.
    pub upstream_version: Option<String>,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Retrieval details, if recorded.
    pub retrieval: Option<RetrievalInfo>,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// License of the upstream source, or null.
    pub license: Option<String>,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Required attribution text, or null.
    pub attribution: Option<String>,
    /// Canonical schema version used by this record.
    pub schema_version: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn source_record_json() -> serde_json::Value {
        json!({
            "source_id": "official.reference",
            "name": "Official reference",
            "url": "https://example.invalid/reference",
            "source_type": "official_reference",
            "publisher_or_project": "strudel",
            "upstream_package": "@strudel/core",
            "upstream_version": "1.0.0",
            "retrieval": {
                "retrieved_at": "2026-12-01",
                "method": "http_get"
            },
            "license": "MIT",
            "attribution": "Strudel contributors",
            "schema_version": "1"
        })
    }

    #[test]
    fn deserializes_source_record() {
        let record: SourceRecord =
            serde_json::from_value(source_record_json()).expect("valid source record");

        assert_eq!(record.source_id.as_str(), "official.reference");
        assert_eq!(record.source_type, SourceType::OfficialReference);
        assert_eq!(
            record.retrieval.unwrap().method.as_deref(),
            Some("http_get")
        );
    }

    #[test]
    fn rejects_missing_required_option_field() {
        let mut value = source_record_json();
        value.as_object_mut().expect("object").remove("license");

        assert!(serde_json::from_value::<SourceRecord>(value).is_err());
    }

    #[test]
    fn rejects_unknown_source_type() {
        let mut value = source_record_json();
        value["source_type"] = json!("not_a_type");

        assert!(serde_json::from_value::<SourceRecord>(value).is_err());
    }

    #[test]
    fn rejects_invalid_source_id() {
        let mut value = source_record_json();
        value["source_id"] = json!("Official reference");

        assert!(serde_json::from_value::<SourceRecord>(value).is_err());
    }

    #[test]
    fn source_ref_rejects_unknown_fields() {
        let value = json!({
            "source_id": "official.reference",
            "source_type": "official_reference"
        });

        assert!(serde_json::from_value::<SourceRef>(value).is_err());
    }

    #[test]
    fn source_ref_serializes_as_object() {
        let reference = SourceRef {
            source_id: SourceId::new("official.reference").expect("valid source ID"),
        };
        let value = serde_json::to_value(reference).expect("serializable source reference");

        assert_eq!(value["source_id"], "official.reference");
    }
}
