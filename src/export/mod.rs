//! Reproducible exports for Strudel Atlas.

use serde_json::{Value, json, to_string_pretty};

use crate::model::{Entity, SourceRecord};

/// Full JSON dataset export (pretty).
pub fn full_json(entities: &[&Entity]) -> String {
    serde_json::to_string_pretty(entities).unwrap_or_else(|_| "[]".to_string())
}

/// Compact JSON export.
pub fn compact_json(entities: &[&Entity]) -> String {
    serde_json::to_string(entities).unwrap_or_else(|_| "[]".to_string())
}

/// Entity-specific JSON export.
pub fn entity_json(entity: &Entity) -> String {
    serde_json::to_string_pretty(entity).unwrap_or_default()
}

/// Full source catalog export, including license and attribution metadata.
pub fn source_catalog(sources: &[SourceRecord]) -> String {
    serde_json::to_string_pretty(sources).unwrap_or_else(|_| "[]".to_string())
}

/// Metadata for the generated dataset artifacts.
///
/// The entity exports are plain arrays, so version and provenance information
/// is published alongside them rather than changing their shape.
pub fn dataset_metadata(manifest: &Value, entity_count: usize, source_count: usize) -> String {
    fn text<'a>(manifest: &'a Value, key: &str) -> &'a str {
        manifest
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("unknown")
    }

    to_string_pretty(&json!({
        "schema_version": text(manifest, "schema_version"),
        "dataset_version": text(manifest, "dataset_version"),
        "entity_count": entity_count,
        "source_count": source_count,
        "entity_export": "generated/dataset.json",
        "compact_export": "generated/dataset.compact.json",
        "markdown_export": "generated/reference.md",
        "sources_export": "generated/sources.json",
        "export_format": "entity-array"
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

/// Generated Markdown reference.
pub fn markdown(entities: &[&Entity]) -> String {
    let mut out = String::new();
    out.push_str("# Strudel Atlas Reference\n\n");
    for e in entities {
        out.push_str(&format!("## {}\n\n", e.common().name));
        out.push_str(&format!("- ID: `{}`\n", e.id()));
        out.push_str(&format!("- Type: `{:?}`\n", e.common().entity_type));
        if let Some(d) = &e.common().description {
            out.push_str(&format!("\n{}\n", d));
        }
        out.push('\n');
    }
    out
}
