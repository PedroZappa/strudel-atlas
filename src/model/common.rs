use serde::{Deserialize, Deserializer, Serialize};

use super::id::EntityId;
use super::source::SourceRef;
use super::version::VersionMetadata;

/// Entity kinds supported by the initial Atlas model.
///
/// The JSON representation is strict snake_case. Unknown values are rejected
/// during deserialization rather than silently coerced into another kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    /// Global or standalone Strudel function.
    Function,
    /// Pattern method invoked with dot syntax.
    Method,
    /// Language-level syntax construct.
    SyntaxConstruct,
    /// Language operator.
    Operator,
    /// Named function or method parameter.
    Parameter,
    /// Language or value type.
    Type,
    /// Composable expression form.
    Expression,
    /// General language feature.
    LanguageFeature,
    /// Mini-Notation operator with symbolic syntax.
    MiniNotationOperator,
    /// Mini-Notation structural construct.
    MiniNotationConstruct,
    /// Operation on patterns.
    PatternOperation,
    /// Transformation applied to patterns.
    PatternTransformation,
    /// Timing or rhythm construct.
    TimingConstruct,
    /// Conditional construct.
    ConditionalConstruct,
    /// Ecosystem package.
    Package,
    /// Package module.
    Module,
    /// Integration between ecosystem components.
    Integration,
    /// Communication or interchange protocol.
    Protocol,
    /// Audio or visual output backend.
    OutputBackend,
    /// Sound synthesizer.
    Synthesizer,
    /// Waveform oscillator.
    Oscillator,
    /// Playable instrument definition.
    Instrument,
    /// Individual audio sample.
    Sample,
    /// Collection of audio samples.
    SampleBank,
    /// Audio effect.
    Effect,
    /// Signal filter.
    Filter,
    /// Amplitude or modulation envelope.
    Envelope,
    /// Modulation source or unit.
    Modulator,
    /// Musical note.
    Note,
    /// Musical scale.
    Scale,
    /// Musical chord.
    Chord,
    /// Musical interval.
    Interval,
    /// Chord voicing.
    Voicing,
    /// Tuning system.
    TuningSystem,
    /// Conceptual reference entry.
    Concept,
    /// Compositional or technical technique.
    Technique,
    /// Practical compositional recipe.
    Recipe,
    /// Standalone code example.
    Example,
    /// Tutorial entry.
    Tutorial,
    /// Development or composition workflow.
    Workflow,
}

/// Honesty level of a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    /// Independently verified against authoritative sources.
    Verified,
    /// Derived from official documentation without independent verification.
    DocumentationDerived,
    /// Verified directly against upstream source code.
    SourceVerified,
    /// Only part of the record has been verified.
    PartiallyVerified,
    /// Not yet verified.
    Unverified,
    /// Known to be deprecated upstream.
    Deprecated,
    /// Verification state is unknown.
    Unknown,
}

/// Typed relationship from an entity to another canonical entity.
///
/// The JSON representation is strict snake_case. [`RelationshipType::allows_cycles`]
/// applies the accepted cycle policy from ADR-0006.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    /// General association; cycles are permitted.
    RelatedTo,
    /// Target is the canonical entity for this alias.
    AliasOf,
    /// Entity belongs to the target package.
    BelongsToPackage,
    /// Entity uses the target; cycles are permitted.
    Uses,
    /// Entity requires the target; cycles are permitted.
    Requires,
    /// Entity extends the target.
    Extends,
    /// Entity implements the target concept.
    ImplementsConcept,
    /// Syntax constructs the target entity.
    SyntaxFor,
    /// Syntax is parsed as the target construct.
    ParsedAs,
    /// Record is an example of the target entity.
    ExampleOf,
    /// Entity replaces the target.
    ReplacementFor,
    /// Entity is deprecated in favor of the target.
    DeprecatedInFavorOf,
    /// Entity was introduced in the target version.
    IntroducedInVersion,
    /// Entity was removed in the target version.
    RemovedInVersion,
}

impl RelationshipType {
    /// Whether cycles are permitted for this relationship type.
    ///
    /// ADR-0006 allows cycles only for mutual relevance and dependency
    /// relations. Identity, ownership, hierarchy, order and replacement
    /// relations must remain acyclic.
    pub fn allows_cycles(self) -> bool {
        matches!(self, Self::RelatedTo | Self::Uses | Self::Requires)
    }
}

/// Minimal typed relationship carried by common entity metadata.
///
/// The relation carries its cycle policy through [`RelationshipType::allows_cycles`].
/// Target resolution, duplicate detection and graph validation are added with
/// the validation model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelationshipRef {
    /// Typed relationship to the target entity.
    pub relation: RelationshipType,
    /// Canonical ID of the related entity.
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
    /// Validated canonical entity ID.
    pub id: EntityId,
    /// Declared entity kind; determines the required ID prefix.
    pub entity_type: EntityType,
    /// Canonical display name.
    pub name: String,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Short reference description, or null when unavailable.
    pub description: Option<String>,
    /// Credit for externally sourced prose or examples, when applicable.
    #[serde(default)]
    pub attribution: Option<String>,
    /// Alternative names that resolve to this entity.
    pub aliases: Vec<String>,
    /// Category labels used for grouping and filtering.
    pub categories: Vec<String>,
    /// Free-form tags used for filtering.
    pub tags: Vec<String>,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Owning package name, or null when unknown.
    pub package: Option<String>,
    /// Source references supporting this record.
    pub sources: Vec<SourceRef>,
    /// Typed relationships to other canonical entities.
    pub relationships: Vec<RelationshipRef>,
    /// Honesty level of the record's information.
    pub verification: VerificationStatus,
    #[serde(deserialize_with = "deserialize_required_option")]
    /// Opaque upstream version string, or null when unknown.
    pub version: Option<String>,
    #[serde(default)]
    /// Version lifecycle and change metadata.
    pub version_metadata: VersionMetadata,
    /// Canonical schema version used by this record.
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
            #[serde(default)]
            attribution: Option<String>,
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
            #[serde(default)]
            version_metadata: VersionMetadata,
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
            attribution: fields.attribution,
            aliases: fields.aliases,
            categories: fields.categories,
            tags: fields.tags,
            package: fields.package,
            sources: fields.sources,
            relationships: fields.relationships,
            verification: fields.verification,
            version: fields.version,
            version_metadata: fields.version_metadata,
            schema_version: fields.schema_version,
        })
    }
}

/// Requires an `Option` field to be present while still accepting JSON `null`.
pub(crate) fn deserialize_required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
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
                "source_id": "official.reference"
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
        assert_eq!(common.sources[0].source_id.as_str(), "official.reference");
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
    fn relationship_cycle_policy_matches_adr_0006() {
        for relation in [
            RelationshipType::RelatedTo,
            RelationshipType::Uses,
            RelationshipType::Requires,
        ] {
            assert!(relation.allows_cycles(), "{relation:?}");
        }

        for relation in [
            RelationshipType::AliasOf,
            RelationshipType::BelongsToPackage,
            RelationshipType::Extends,
            RelationshipType::ImplementsConcept,
            RelationshipType::SyntaxFor,
            RelationshipType::ParsedAs,
            RelationshipType::ExampleOf,
            RelationshipType::ReplacementFor,
            RelationshipType::DeprecatedInFavorOf,
            RelationshipType::IntroducedInVersion,
            RelationshipType::RemovedInVersion,
        ] {
            assert!(!relation.allows_cycles(), "{relation:?}");
        }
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

    #[test]
    fn deserializes_version_metadata() {
        let mut value = entity_json();
        value["version_metadata"] = json!({
            "introduced_in": "1.0.0",
            "deprecated_in": null,
            "removed_in": null,
            "signature_changes": [{
                "version": "1.1.0",
                "signature": "sound(name, options)",
                "description": null
            }],
            "behavior_changes": [],
            "compatibility": [],
            "examples": []
        });

        let common: EntityCommon = serde_json::from_value(value).expect("valid version metadata");
        assert_eq!(
            common.version_metadata.introduced_in.as_deref(),
            Some("1.0.0")
        );
        assert_eq!(
            common.version_metadata.signature_changes[0]
                .signature
                .as_deref(),
            Some("sound(name, options)")
        );
    }
}
