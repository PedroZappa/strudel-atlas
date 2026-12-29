//! Reproducible exports for Strudel Atlas.

pub mod live_docs;

use serde_json::{Value, json, to_string_pretty};

use crate::model::{Entity, SourceRecord};
use crate::text::sanitize_text;

/// Full JSON dataset export (pretty).
///
/// # Errors
///
/// Returns [`serde_json::Error`] if an entity cannot be serialized.
pub fn full_json(entities: &[&Entity]) -> Result<String, serde_json::Error> {
    to_string_pretty(entities)
}

/// Compact JSON export.
///
/// # Errors
///
/// Returns [`serde_json::Error`] if an entity cannot be serialized.
pub fn compact_json(entities: &[&Entity]) -> Result<String, serde_json::Error> {
    serde_json::to_string(entities)
}

/// Entity-specific JSON export.
///
/// # Errors
///
/// Returns [`serde_json::Error`] if the entity cannot be serialized.
pub fn entity_json(entity: &Entity) -> Result<String, serde_json::Error> {
    to_string_pretty(entity)
}

/// Full source catalog export, including license and attribution metadata.
///
/// # Errors
///
/// Returns [`serde_json::Error`] if a source record cannot be serialized.
pub fn source_catalog(sources: &[SourceRecord]) -> Result<String, serde_json::Error> {
    to_string_pretty(sources)
}

/// Metadata for the generated dataset artifacts.
///
/// The entity exports are plain arrays, so version and provenance information
/// is published alongside them rather than changing their shape.
///
/// # Errors
///
/// Returns [`serde_json::Error`] if the metadata cannot be serialized.
pub fn dataset_metadata(
    manifest: &Value,
    entity_count: usize,
    source_count: usize,
) -> Result<String, serde_json::Error> {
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
        "live_docs_export": "generated/live-docs-normalized.json",
        "export_format": "entity-array"
    }))
}

/// Generated Markdown reference with sanitized prose and canonical snake_case
/// entity types.
///
/// # Errors
///
/// Returns [`serde_json::Error`] if an entity type cannot be serialized.
pub fn markdown(entities: &[&Entity]) -> Result<String, serde_json::Error> {
    let mut out = String::new();
    out.push_str("# Strudel Atlas Reference\n\n");
    for entity in entities {
        let entity_type = serde_json::to_value(entity.common().entity_type)?;
        let entity_type = entity_type.as_str().unwrap_or("unknown");
        out.push_str(&format!("## {}\n\n", sanitize_text(&entity.common().name)));
        out.push_str(&format!("- ID: `{}`\n", entity.id()));
        out.push_str(&format!("- Type: `{entity_type}`\n"));
        if let Some(description) = &entity.common().description {
            out.push_str(&format!("\n{}\n", sanitize_text(description)));
        }
        out.push('\n');
    }
    Ok(out.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{BasicEntity, EntityCommon, EntityId, EntityType, VerificationStatus};

    fn entity(id: &str, name: &str, description: &str) -> Entity {
        Entity::Concept(BasicEntity {
            common: EntityCommon {
                id: EntityId::new(id).unwrap(),
                entity_type: EntityType::Concept,
                name: name.to_string(),
                description: Some(description.to_string()),
                attribution: None,
                aliases: Vec::new(),
                categories: Vec::new(),
                tags: Vec::new(),
                package: None,
                sources: Vec::new(),
                relationships: Vec::new(),
                verification: VerificationStatus::DocumentationDerived,
                version: None,
                version_metadata: Default::default(),
                schema_version: "1".to_string(),
            },
            detail: None,
            examples: Vec::new(),
        })
    }

    #[test]
    fn exports_are_deterministic_and_preserve_ids() {
        let a = entity("concept.a", "A", "Description A");
        let b = entity("concept.b", "B", "Description B");
        let items = [&a, &b];
        assert_eq!(full_json(&items).unwrap(), full_json(&items).unwrap());
        assert_eq!(compact_json(&items).unwrap(), compact_json(&items).unwrap());
        assert!(full_json(&items).unwrap().contains("concept.a"));
        assert!(entity_json(&a).unwrap().contains("concept.a"));
    }

    #[test]
    fn markdown_uses_snake_case_types_and_strips_control_characters() {
        let a = entity("concept.a", "\x1b[31mA\x1b[0m", "\x1b]0;spoof\x07Prose\x00");
        let markdown = markdown(&[&a]).unwrap();
        assert!(markdown.contains("## A\n"));
        assert!(markdown.contains("- Type: `concept`\n"));
        assert!(markdown.contains("\nProse"));
        assert!(!markdown.ends_with('\n'));
        assert!(!markdown.contains('\x1b'));
        assert!(!markdown.contains('\0'));
    }
}
