//! Reproducible exports for Strudel Atlas.

use crate::model::Entity;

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
