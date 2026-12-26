//! Dataset validation against the canonical knowledge model.
//!
//! Validation is read-only: it reports problems and never repairs canonical
//! data. Errors prevent publication; warnings are informational.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Atlas;

/// Result of validating a loaded Atlas dataset.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ValidationReport {
    /// Number of loaded canonical entities.
    pub entities: usize,
    /// Number of source catalog records.
    pub sources: usize,
    /// Errors that prevent dataset publication.
    pub errors: Vec<String>,
    /// Non-blocking warnings.
    pub warnings: Vec<String>,
}

impl ValidationReport {
    /// Whether the report contains no errors.
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Validate the canonical dataset in `atlas`.
pub fn validate_dataset(atlas: &Atlas) -> ValidationReport {
    let mut report = ValidationReport {
        entities: atlas.len(),
        sources: atlas.sources().len(),
        errors: Vec::new(),
        warnings: Vec::new(),
    };

    // In-memory and embedded Atlases have no filesystem root; disk checks
    // against a relative "data/" path would depend on the process CWD.
    let file_ids = if atlas.root().as_os_str().is_empty() {
        Vec::new()
    } else {
        entity_ids_on_disk(&atlas.root().join("data"))
    };
    let mut seen = BTreeSet::new();
    for id in &file_ids {
        if !seen.insert(id.clone()) {
            report.errors.push(format!("id.duplicate: {id}"));
        }
    }
    if file_ids.len() > atlas.len() {
        report.errors.push(format!(
            "dataset.load: {} files but {} entities loaded",
            file_ids.len(),
            atlas.len()
        ));
    }

    let source_ids: BTreeSet<&str> = atlas
        .sources()
        .iter()
        .map(|record| record.source_id.as_str())
        .collect();
    let mut alias_owner: BTreeMap<&str, &str> = BTreeMap::new();
    let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for entity in atlas.entities().values() {
        let id = entity.id();
        let common = entity.common();

        if common.schema_version != "1" {
            report.errors.push(format!(
                "schema.version: {id} has schema_version {}",
                common.schema_version
            ));
        }
        if common.description.as_deref().is_none_or(str::is_empty) {
            report.warnings.push(format!("description.empty: {id}"));
        }

        let mut entity_aliases = BTreeSet::new();
        for alias in &common.aliases {
            if !entity_aliases.insert(alias.as_str()) {
                report
                    .errors
                    .push(format!("alias.duplicate: {id} has '{alias}' twice"));
            }
            if let Some(owner) = alias_owner.get(alias.as_str()) {
                let same_name = atlas
                    .get(owner)
                    .is_some_and(|other| other.common().name == common.name);
                let message = format!("alias.collision: '{alias}' belongs to {owner} and {id}");
                if same_name {
                    report.warnings.push(format!(
                        "{message}; shared by a function and method of the same name"
                    ));
                } else {
                    report.errors.push(message);
                }
            } else {
                alias_owner.insert(alias.as_str(), id);
            }
        }

        if common.sources.is_empty() {
            report.warnings.push(format!("sources.empty: {id}"));
        }
        for source in &common.sources {
            if !source_ids.contains(source.source_id.as_str()) {
                report.errors.push(format!(
                    "source.unknown: {id} references unknown source {}",
                    source.source_id
                ));
            }
        }

        if let Some(package) = &common.package
            && atlas.get(&format!("package.{package}")).is_none()
        {
            report.errors.push(format!(
                "package.unknown: {id} references unknown package owner '{package}'"
            ));
        }

        let mut relationships: BTreeSet<(String, &str)> = BTreeSet::new();
        for relationship in &common.relationships {
            if !relationships.insert((
                relation_name(relationship.relation).to_string(),
                relationship.target.as_str(),
            )) {
                report.errors.push(format!(
                    "relationship.duplicate: {id} has {} -> {} twice",
                    relation_name(relationship.relation),
                    relationship.target
                ));
            }
            if atlas.get(&relationship.target).is_none() {
                report.errors.push(format!(
                    "relationship.target: {id} references missing {}",
                    relationship.target
                ));
                continue;
            }
            if relationship.target == id && !relationship.relation.allows_cycles() {
                report.errors.push(format!(
                    "relationship.self: {id} has {} to itself",
                    relation_name(relationship.relation)
                ));
            }
            if !relationship.relation.allows_cycles() {
                graph
                    .entry(id.to_string())
                    .or_default()
                    .insert(relationship.target.clone());
            }
        }
    }

    for cycle in detect_cycles(&graph) {
        report
            .errors
            .push(format!("relationship.cycle: {}", cycle.join(" -> ")));
    }

    for file_id in &file_ids {
        if atlas.get(file_id).is_none() {
            report
                .errors
                .push(format!("dataset.load: {file_id} was not loaded"));
        }
    }

    report
}

fn entity_ids_on_disk(root: &Path) -> Vec<String> {
    let mut ids = Vec::new();
    collect_ids(root, &mut ids);
    ids
}

fn collect_ids(root: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            collect_ids(&path, out);
        } else if path.extension().and_then(|value| value.to_str()) == Some("json")
            && path.file_name().and_then(|value| value.to_str()) != Some("manifest.json")
            && let Ok(text) = fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
            && let Some(id) = value.get("id").and_then(serde_json::Value::as_str)
        {
            out.push(id.to_string());
        }
    }
}

fn relation_name(relation: crate::model::RelationshipType) -> &'static str {
    match relation {
        crate::model::RelationshipType::RelatedTo => "related_to",
        crate::model::RelationshipType::AliasOf => "alias_of",
        crate::model::RelationshipType::BelongsToPackage => "belongs_to_package",
        crate::model::RelationshipType::Uses => "uses",
        crate::model::RelationshipType::Requires => "requires",
        crate::model::RelationshipType::Extends => "extends",
        crate::model::RelationshipType::ImplementsConcept => "implements_concept",
        crate::model::RelationshipType::SyntaxFor => "syntax_for",
        crate::model::RelationshipType::ParsedAs => "parsed_as",
        crate::model::RelationshipType::ExampleOf => "example_of",
        crate::model::RelationshipType::ReplacementFor => "replacement_for",
        crate::model::RelationshipType::DeprecatedInFavorOf => "deprecated_in_favor_of",
        crate::model::RelationshipType::IntroducedInVersion => "introduced_in_version",
        crate::model::RelationshipType::RemovedInVersion => "removed_in_version",
    }
}

fn detect_cycles(graph: &BTreeMap<String, BTreeSet<String>>) -> Vec<Vec<String>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Visiting,
        Done,
    }

    fn visit(
        node: &str,
        graph: &BTreeMap<String, BTreeSet<String>>,
        states: &mut BTreeMap<String, State>,
        path: &mut Vec<String>,
        cycles: &mut Vec<Vec<String>>,
    ) {
        states.insert(node.to_string(), State::Visiting);
        path.push(node.to_string());
        if let Some(edges) = graph.get(node) {
            for next in edges {
                match states.get(next.as_str()) {
                    Some(State::Visiting) => {
                        let start = path.iter().position(|id| id == next).unwrap_or(0);
                        let mut cycle = path[start..].to_vec();
                        cycle.push(next.clone());
                        cycles.push(cycle);
                    }
                    None => visit(next, graph, states, path, cycles),
                    Some(State::Done) => {}
                }
            }
        }
        path.pop();
        states.insert(node.to_string(), State::Done);
    }

    let mut states = BTreeMap::new();
    let mut cycles = Vec::new();
    for node in graph.keys() {
        if !states.contains_key(node.as_str()) {
            let mut path = Vec::new();
            visit(node, graph, &mut states, &mut path, &mut cycles);
        }
    }
    cycles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Entity, EntityCommon, EntityId, EntityType, VerificationStatus};

    fn entity(id: &str, target: Option<&str>) -> Entity {
        let mut relationships = Vec::new();
        if let Some(target) = target {
            relationships.push(crate::model::RelationshipRef {
                relation: crate::model::RelationshipType::BelongsToPackage,
                target: target.to_string(),
            });
        }
        Entity::Concept(crate::model::BasicEntity {
            common: EntityCommon {
                id: EntityId::new(id).unwrap(),
                entity_type: EntityType::Concept,
                name: id.to_string(),
                description: Some("Test entity".to_string()),
                attribution: None,
                aliases: Vec::new(),
                categories: Vec::new(),
                tags: Vec::new(),
                package: None,
                sources: Vec::new(),
                relationships,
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
    fn in_memory_atlas_validation_ignores_working_directory() {
        let atlas = Atlas::from_entities(vec![entity("concept.a", None)]);
        let report = validate_dataset(&atlas);
        assert!(report.is_valid(), "{:#?}", report.errors);
    }

    #[test]
    fn reports_missing_relationship_targets_and_cycles() {
        let atlas = Atlas::from_entities(vec![
            entity("concept.a", Some("concept.b")),
            entity("concept.b", Some("concept.a")),
            entity("concept.c", Some("concept.missing")),
        ]);
        let report = validate_dataset(&atlas);
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.starts_with("relationship.target"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.starts_with("relationship.cycle"))
        );
    }
}
