//! Embedded copies of the committed dataset artifacts.
//!
//! Enabled by default through the `embedded-data` feature to compile these
//! constants into the library. This lets consumers build standalone binaries
//! without referencing files outside their own crate at build time. The
//! canonical data still lives under `data/` and `sources/`; these are generated
//! constants, not a second knowledge source. Disable default features to omit
//! the embedded artifacts.

use crate::{Atlas, AtlasError};

/// Generated entity array from `generated/dataset.json`.
pub const DATASET_JSON: &str = include_str!("../generated/dataset.json");

/// Source catalog from `sources/sources.json`.
pub const SOURCES_JSON: &str = include_str!("../sources/sources.json");

/// Dataset manifest from `data/manifest.json`.
pub const MANIFEST_JSON: &str = include_str!("../data/manifest.json");

/// Open an Atlas directly from the embedded artifacts, including the source
/// catalog and manifest.
///
/// # Errors
///
/// Returns [`AtlasError::Json`] if an embedded artifact fails to deserialize.
pub fn open() -> Result<Atlas, AtlasError> {
    Atlas::from_json_with_metadata(DATASET_JSON, SOURCES_JSON, MANIFEST_JSON)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_artifacts_parse() {
        let atlas = open().expect("embedded dataset");
        assert!(!atlas.is_empty());
        assert_eq!(atlas.len(), 979);
        assert_eq!(atlas.sources().len(), 44);
        assert_eq!(atlas.manifest()["dataset_version"].as_str(), Some("0.2.0"));

        let sources: Vec<serde_json::Value> =
            serde_json::from_str(SOURCES_JSON).expect("embedded sources");
        assert!(!sources.is_empty());

        let manifest: serde_json::Value =
            serde_json::from_str(MANIFEST_JSON).expect("embedded manifest");
        assert_eq!(manifest["dataset_version"].as_str(), Some("0.2.0"));
    }
}
