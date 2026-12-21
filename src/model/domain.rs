use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::common::{EntityCommon, VerificationStatus};

/// How a callable entity is invoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvocationKind {
    GlobalFunction,
    PatternMethod,
    FunctionAlias,
    HigherOrderFunction,
    ControlFunction,
    RuntimeSpecificFunction,
}

/// Associativity of a Mini-Notation operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Associativity {
    Left,
    Right,
    NonAssociative,
}

/// Package maintenance state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaintenanceStatus {
    Active,
    Maintained,
    Deprecated,
    Unknown,
}

/// Practical complexity of a recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Complexity {
    Beginner,
    Intermediate,
    Advanced,
}

/// Parameter definition shared by callable and audio entities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    pub parameter_type: String,
    #[serde(default)]
    pub description: Option<String>,
    pub required: bool,
    #[serde(default)]
    pub default: Option<Value>,
    #[serde(default)]
    pub pattern_compatible: Option<bool>,
    #[serde(default)]
    pub units: Option<String>,
    #[serde(default)]
    pub examples: Vec<String>,
}

/// Explicit mapping from a parser-specific node to Atlas syntax metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParserMapping {
    pub parser: String,
    pub node_type: String,
}

/// API or syntax example attached to an entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Example {
    #[serde(default)]
    pub name: Option<String>,
    pub code: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub verification: Option<VerificationStatus>,
}

/// Fields shared by function and method records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionDetails {
    pub invocation: InvocationKind,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub parameters: Vec<Parameter>,
    #[serde(default)]
    pub returns: Option<String>,
    #[serde(default)]
    pub constraints: Vec<String>,
    #[serde(default)]
    pub examples: Vec<Example>,
}

/// Global, alias, higher-order and control function records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    #[serde(flatten)]
    pub details: FunctionDetails,
}

/// Pattern method records. Kept separate because methods are not assumed equivalent to functions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MethodEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    #[serde(flatten)]
    pub details: FunctionDetails,
}

/// Mini-Notation operator, construct, modifier, token or timing expression.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MiniNotationEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    pub symbol: String,
    #[serde(default)]
    pub semantics: Option<String>,
    #[serde(default)]
    pub operand_rules: Vec<String>,
    #[serde(default)]
    pub constraints: Vec<String>,
    #[serde(default)]
    pub nesting_rules: Option<String>,
    #[serde(default)]
    pub precedence: Option<u32>,
    #[serde(default)]
    pub associativity: Option<Associativity>,
    #[serde(default)]
    pub parser_mappings: Vec<ParserMapping>,
    #[serde(default)]
    pub ast_mapping: Option<String>,
    #[serde(default)]
    pub examples: Vec<Example>,
}

/// Package, module, protocol or output-backend record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackageEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    pub package_id: String,
    #[serde(default)]
    pub upstream_version: Option<String>,
    #[serde(default)]
    pub responsibility: Option<String>,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub exports: Vec<String>,
    #[serde(default)]
    pub documentation: Vec<String>,
    #[serde(default)]
    pub maintenance_status: Option<MaintenanceStatus>,
}

/// Synthesizer, oscillator, sample, effect, filter, envelope or modulator record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    #[serde(default)]
    pub audio_domain: Option<String>,
    #[serde(default)]
    pub control_domain: Option<String>,
    #[serde(default)]
    pub signal_behavior: Option<String>,
    #[serde(default)]
    pub routing: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub parameters: Vec<Parameter>,
    #[serde(default)]
    pub examples: Vec<Example>,
}

/// Note, scale, chord, interval, voicing or tuning-system record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicTheoryEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    #[serde(default)]
    pub theory_domain: Option<String>,
    #[serde(default)]
    pub notes: Vec<String>,
    #[serde(default)]
    pub intervals: Vec<String>,
    #[serde(default)]
    pub tuning: Option<String>,
    #[serde(default)]
    pub related_entities: Vec<String>,
    #[serde(default)]
    pub examples: Vec<Example>,
}

/// Practical compositional recipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    #[serde(default)]
    pub purpose: Option<String>,
    pub code: String,
    pub complexity: Complexity,
    #[serde(default)]
    pub required_concepts: Vec<String>,
    #[serde(default)]
    pub functions_used: Vec<String>,
    #[serde(default)]
    pub packages_required: Vec<String>,
    #[serde(default)]
    pub expected_behavior: Option<String>,
}

/// Standalone example entity, distinct from API examples embedded in other records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExampleEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    pub code: String,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub explanation: Option<String>,
}

/// Narrow record for simple kinds that do not yet need domain-specific fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BasicEntity {
    #[serde(flatten)]
    pub common: EntityCommon,
    #[serde(default)]
    pub detail: Option<String>,
    #[serde(default)]
    pub examples: Vec<Example>,
}

#[cfg(test)]
mod tests {
    use super::super::{EntityId, EntityType};
    use super::*;
    use serde_json::{Map, Value, json};

    fn common_json(entity_type: &str) -> Value {
        let parsed_type: EntityType =
            serde_json::from_value(json!(entity_type)).expect("valid entity type");
        json!({
            "id": format!("{}.test-entity", EntityId::prefix_for(parsed_type)),
            "entity_type": entity_type,
            "name": "Test entity",
            "description": null,
            "aliases": [],
            "categories": [],
            "tags": [],
            "package": null,
            "sources": [],
            "relationships": [],
            "verification": "unverified",
            "version": null,
            "schema_version": "1"
        })
    }

    fn with_fields(entity_type: &str, extra: Value) -> Value {
        let mut value = common_json(entity_type);
        let extra = extra.as_object().expect("object").clone();
        value
            .as_object_mut()
            .expect("object")
            .extend(extra.into_iter().collect::<Map<_, _>>());
        value
    }

    fn function_details() -> Value {
        json!({
            "invocation": "global_function",
            "signature": "sound(name)",
            "parameters": [{
                "name": "name",
                "parameter_type": "string",
                "description": null,
                "required": true,
                "default": null,
                "pattern_compatible": false,
                "units": null,
                "examples": []
            }],
            "returns": "pattern",
            "constraints": [],
            "examples": []
        })
    }

    #[test]
    fn deserializes_function_entity() {
        let value = with_fields("function", function_details());
        let entity: FunctionEntity = serde_json::from_value(value).expect("valid function entity");

        assert_eq!(
            entity.common.entity_type,
            super::super::EntityType::Function
        );
        assert_eq!(entity.details.invocation, InvocationKind::GlobalFunction);
        assert_eq!(entity.details.parameters[0].name, "name");
    }

    #[test]
    fn deserializes_method_entity() {
        let mut details = function_details();
        details["invocation"] = json!("pattern_method");
        let value = with_fields("method", details);
        let entity: MethodEntity = serde_json::from_value(value).expect("valid method entity");

        assert_eq!(entity.details.invocation, InvocationKind::PatternMethod);
    }

    #[test]
    fn deserializes_mini_notation_entity() {
        let value = with_fields(
            "mini_notation_operator",
            json!({
                "symbol": "{}",
                "semantics": null,
                "operand_rules": ["sequence"],
                "constraints": [],
                "nesting_rules": null,
                "precedence": null,
                "associativity": null,
                "parser_mappings": [{
                    "parser": "tree_sitter",
                    "node_type": "mini_polymeter"
                }],
                "ast_mapping": null,
                "examples": []
            }),
        );
        let entity: MiniNotationEntity =
            serde_json::from_value(value).expect("valid mini-notation entity");

        assert_eq!(entity.symbol, "{}");
        assert_eq!(entity.parser_mappings[0].node_type, "mini_polymeter");
    }

    #[test]
    fn deserializes_package_entity() {
        let value = with_fields(
            "package",
            json!({
                "package_id": "@strudel/core",
                "responsibility": null,
                "repository": "https://example.invalid/core",
                "dependencies": [],
                "exports": ["sound"],
                "documentation": [],
                "maintenance_status": "active"
            }),
        );
        let entity: PackageEntity = serde_json::from_value(value).expect("valid package entity");

        assert_eq!(entity.package_id, "@strudel/core");
        assert_eq!(entity.maintenance_status, Some(MaintenanceStatus::Active));
    }

    #[test]
    fn deserializes_audio_entity() {
        let value = with_fields(
            "effect",
            json!({
                "audio_domain": "time",
                "control_domain": "delay_time",
                "signal_behavior": null,
                "routing": [],
                "dependencies": [],
                "parameters": [],
                "examples": []
            }),
        );
        let entity: AudioEntity = serde_json::from_value(value).expect("valid audio entity");

        assert_eq!(entity.audio_domain.as_deref(), Some("time"));
    }

    #[test]
    fn deserializes_music_theory_entity() {
        let value = with_fields(
            "scale",
            json!({
                "theory_domain": "minor",
                "notes": ["a", "c", "e"],
                "intervals": ["3", "4", "5"],
                "tuning": null,
                "related_entities": [],
                "examples": []
            }),
        );
        let entity: MusicTheoryEntity =
            serde_json::from_value(value).expect("valid music theory entity");

        assert_eq!(entity.notes, vec!["a", "c", "e"]);
    }

    #[test]
    fn deserializes_recipe_entity() {
        let value = with_fields(
            "recipe",
            json!({
                "purpose": "Build a bassline",
                "code": "note(\"c2\")",
                "complexity": "beginner",
                "required_concepts": [],
                "functions_used": ["note"],
                "packages_required": ["core"],
                "expected_behavior": null
            }),
        );
        let entity: RecipeEntity = serde_json::from_value(value).expect("valid recipe entity");

        assert_eq!(entity.complexity, Complexity::Beginner);
    }

    #[test]
    fn deserializes_example_and_basic_entities() {
        let example_value = with_fields(
            "example",
            json!({
                "code": "sound(\"bd\")",
                "target": "function.sound",
                "explanation": null
            }),
        );
        let example: ExampleEntity =
            serde_json::from_value(example_value).expect("valid example entity");
        assert_eq!(example.code, "sound(\"bd\")");

        let basic_value = with_fields(
            "concept",
            json!({
                "detail": "A pattern describes time.",
                "examples": []
            }),
        );
        let basic: BasicEntity = serde_json::from_value(basic_value).expect("valid basic entity");
        assert_eq!(basic.detail.as_deref(), Some("A pattern describes time."));
    }

    #[test]
    fn rejects_unknown_invocation_kind() {
        let mut value = with_fields("function", function_details());
        value["invocation"] = json!("not_a_kind");

        assert!(serde_json::from_value::<FunctionEntity>(value).is_err());
    }
}
