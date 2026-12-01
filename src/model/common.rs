use serde::{Deserialize, Deserializer, Serialize};

use super::id::EntityId;

/// Entity kinds supported by the initial Atlas model.
///
/// The JSON representation is strict snake_case. Unknown values are rejected
/// during deserialization rather than silently coerced into another kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    Function,
    Method,
    SyntaxConstruct,
    Operator,
    Parameter,
    Type,
    Expression,
    LanguageFeature,
    MiniNotationOperator,
    MiniNotationConstruct,
    PatternOperation,
    PatternTransformation,
    TimingConstruct,
    ConditionalConstruct,
    Package,
    Module,
    Integration,
    Protocol,
    OutputBackend,
    Synthesizer,
    Oscillator,
    Instrument,
    Sample,
    SampleBank,
    Effect,
    Filter,
    Envelope,
    Modulator,
    Note,
    Scale,
    Chord,
    Interval,
    Voicing,
    TuningSystem,
    Concept,
    Technique,
    Recipe,
    Example,
    Tutorial,
    Workflow,
}

/// Honesty level of a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    Verified,
    DocumentationDerived,
    SourceVerified,
    PartiallyVerified,
    Unverified,
    Deprecated,
    Unknown,
}

/// Provenance category for a source reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    OfficialReference,
    OfficialTutorial,
    OfficialWorkshop,
    UpstreamSourceCode,
    PackageManifest,
    OfficialRepository,
    CommunityDocumentation,
    ThirdPartyDocumentation,
    ProjectAuthoredExplanation,
}

/// Typed relationship from an entity to another canonical entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    RelatedTo,
    AliasOf,
    BelongsToPackage,
    Uses,
    Requires,
    Extends,
    ImplementsConcept,
    SyntaxFor,
    ParsedAs,
    ExampleOf,
    ReplacementFor,
    DeprecatedInFavorOf,
    IntroducedInVersion,
    RemovedInVersion,
}

/// Minimal source reference carried by common entity metadata.
///
/// Full source records are expanded in later ingestion/model work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRef {
    pub source_id: String,
    pub source_type: SourceType,
    pub url: Option<String>,
}

/// Minimal typed relationship carried by common entity metadata.
///
/// Cycle validation and target validation are added with the validation model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelationshipRef {
    pub relation: RelationshipType,
    pub target: String,
}

/// Metadata shared by every canonical entity.
///
/// Deserialization validates the canonical ID syntax and rejects IDs whose
/// namespace conflicts with the declared entity type.
///
/// These fields are flattened into each entity's canonical JSON object. Scalar
/// values that are unknown are represented explicitly as `null`; missing fields
/// are rejected during deserialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntityCommon {
    pub id: EntityId,
    pub entity_type: EntityType,
    pub name: String,
    #[serde(deserialize_with = "deserialize_required_option")]
    pub description: Option<String>,
    pub aliases: Vec<String>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    #[serde(deserialize_with = "deserialize_required_option")]
    pub package: Option<String>,
    pub sources: Vec<SourceRef>,
    pub relationships: Vec<RelationshipRef>,
    pub verification: VerificationStatus,
    #[serde(deserialize_with = "deserialize_required_option")]
    pub version: Option<String>,
    pub schema_version: String,
}

impl<'de> Deserialize<'de> for EntityCommon {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct EntityCommonFields {
            id: EntityId,
            entity_type: EntityType,
            name: String,
            #[serde(deserialize_with = "deserialize_required_option")]
            description: Option<String>,
            aliases: Vec<String>,
            categories: Vec<String>,
            tags: Vec<String>,
            #[serde(deserialize_with = "deserialize_required_option")]
            package: Option<String>,
            sources: Vec<SourceRef>,
            relationships: Vec<RelationshipRef>,
            verification: VerificationStatus,
            #[serde(deserialize_with = "deserialize_required_option")]
            version: Option<String>,
            schema_version: String,
        }

        let fields = EntityCommonFields::deserialize(deserializer)?;
        EntityId::validate_with_type(fields.id.as_str(), fields.entity_type)
            .map_err(serde::de::Error::custom)?;

        Ok(Self {
            id: fields.id,
            entity_type: fields.entity_type,
            name: fields.name,
            description: fields.description,
            aliases: fields.aliases,
            categories: fields.categories,
            tags: fields.tags,
            package: fields.package,
            sources: fields.sources,
            relationships: fields.relationships,
            verification: fields.verification,
            version: fields.version,
            schema_version: fields.schema_version,
        })
    }
}

/// Requires an `Option` field to be present while still accepting JSON `null`.
fn deserialize_required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;
    use serde_json::json;

    #[derive(Serialize)]
    struct TestEntity {
        #[serde(flatten)]
        common: EntityCommon,
    }

    fn entity_json() -> serde_json::Value {
        json!({
            "id": "function.jux",
            "entity_type": "function",
            "name": "jux",
            "description": "Reverse the left channel.",
            "aliases": [],
            "categories": ["pattern"],
            "tags": ["stereo"],
            "package": "core",
            "sources": [{
                "source_id": "official.reference",
                "source_type": "official_reference",
                "url": null
            }],
            "relationships": [{
                "relation": "related_to",
                "target": "function.pjux"
            }],
            "verification": "documentation_derived",
            "version": null,
            "schema_version": "1"
        })
    }

    #[test]
    fn deserializes_common_metadata() {
        let common: EntityCommon =
            serde_json::from_value(entity_json()).expect("valid common metadata");

        assert_eq!(common.id.as_str(), "function.jux");
        assert_eq!(common.entity_type, EntityType::Function);
        assert_eq!(
            common.verification,
            VerificationStatus::DocumentationDerived
        );
        assert_eq!(common.version, None);
        assert_eq!(common.sources[0].source_type, SourceType::OfficialReference);
        assert_eq!(
            common.relationships[0].relation,
            RelationshipType::RelatedTo
        );
    }

    #[test]
    fn common_metadata_flattens_to_top_level_json() {
        let common: EntityCommon =
            serde_json::from_value(entity_json()).expect("valid common metadata");
        let value = serde_json::to_value(TestEntity { common }).expect("serializable entity");

        assert_eq!(value["id"], "function.jux");
        assert_eq!(value["entity_type"], "function");
        assert_eq!(value["version"], serde_json::Value::Null);
        assert!(value.get("common").is_none());
    }

    #[test]
    fn rejects_unknown_entity_type() {
        let mut value = entity_json();
        value["entity_type"] = json!("not_a_type");

        assert!(serde_json::from_value::<EntityCommon>(value).is_err());
    }

    #[test]
    fn rejects_missing_required_option_field() {
        let mut value = entity_json();
        value.as_object_mut().expect("object").remove("version");

        assert!(serde_json::from_value::<EntityCommon>(value).is_err());
    }

    #[test]
    fn rejects_invalid_id_syntax() {
        let mut value = entity_json();
        value["id"] = json!("function.jux!");

        assert!(serde_json::from_value::<EntityCommon>(value).is_err());
    }

    #[test]
    fn rejects_id_prefix_that_conflicts_with_entity_type() {
        let mut value = entity_json();
        value["entity_type"] = json!("method");

        assert!(serde_json::from_value::<EntityCommon>(value).is_err());
    }

    #[test]
    fn accepts_domain_specific_mini_notation_id() {
        let mut value = entity_json();
        value["id"] = json!("operator.mini.euclidean");
        value["entity_type"] = json!("mini_notation_operator");

        let common: EntityCommon =
            serde_json::from_value(value).expect("valid mini-notation metadata");
        assert_eq!(common.id.as_str(), "operator.mini.euclidean");
    }
}
