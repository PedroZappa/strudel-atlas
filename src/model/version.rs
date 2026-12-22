use serde::{Deserialize, Serialize};

use super::domain::Example;

/// Opaque, upstream-defined version string.
///
/// Atlas does not require semver. Comparison logic may parse these strings
/// optionally, but the canonical value remains the original upstream string.
pub type VersionString = String;

/// A signature change associated with a version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SignatureChange {
    /// Version in which the signature changed.
    pub version: VersionString,
    #[serde(default)]
    /// Signature valid in this version, if recorded.
    pub signature: Option<String>,
    #[serde(default)]
    /// Description of the change, if recorded.
    pub description: Option<String>,
}

/// A behavior change associated with a version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BehaviorChange {
    /// Version in which the behavior changed.
    pub version: VersionString,
    /// Description of the behavior change.
    pub description: String,
}

/// Compatibility information for a specific version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CompatibilityInfo {
    /// Version covered by this note.
    pub version: VersionString,
    #[serde(default)]
    /// Compatibility note, if available.
    pub description: Option<String>,
}

/// Version lifecycle and change metadata for a canonical entity.
///
/// All version values are opaque strings. Unknown values are represented as
/// `None` or empty collections rather than fabricated defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct VersionMetadata {
    #[serde(default)]
    /// Version in which the entity was introduced, if known.
    pub introduced_in: Option<VersionString>,
    #[serde(default)]
    /// Version in which the entity was deprecated, if known.
    pub deprecated_in: Option<VersionString>,
    #[serde(default)]
    /// Version in which the entity was removed, if known.
    pub removed_in: Option<VersionString>,
    #[serde(default)]
    /// Signature changes recorded per version.
    pub signature_changes: Vec<SignatureChange>,
    #[serde(default)]
    /// Behavior changes recorded per version.
    pub behavior_changes: Vec<BehaviorChange>,
    #[serde(default)]
    /// Version-specific compatibility notes.
    pub compatibility: Vec<CompatibilityInfo>,
    #[serde(default)]
    /// Version-specific examples.
    pub examples: Vec<Example>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_version_metadata_is_empty() {
        let metadata = VersionMetadata::default();

        assert!(metadata.introduced_in.is_none());
        assert!(metadata.deprecated_in.is_none());
        assert!(metadata.removed_in.is_none());
        assert!(metadata.signature_changes.is_empty());
        assert!(metadata.behavior_changes.is_empty());
        assert!(metadata.compatibility.is_empty());
        assert!(metadata.examples.is_empty());
    }

    #[test]
    fn opaque_version_strings_are_preserved() {
        let metadata: VersionMetadata = serde_json::from_str(
            r#"{
                "introduced_in": "strudel@1.2.3-rc.1",
                "deprecated_in": null,
                "removed_in": null,
                "signature_changes": [],
                "behavior_changes": [],
                "compatibility": [],
                "examples": []
            }"#,
        )
        .expect("valid version metadata");

        assert_eq!(
            metadata.introduced_in.as_deref(),
            Some("strudel@1.2.3-rc.1")
        );
    }

    #[test]
    fn behavior_change_requires_description() {
        let result: Result<VersionMetadata, _> = serde_json::from_str(
            r#"{
                "behavior_changes": [{"version": "1.0.0"}]
            }"#,
        );

        assert!(result.is_err());
    }
}
