use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use super::common::EntityCommon;
use super::domain::{
    AudioEntity, BasicEntity, ExampleEntity, FunctionEntity, MethodEntity, MiniNotationEntity,
    MusicTheoryEntity, PackageEntity,
};

/// Union of all canonical entity record types.
///
/// The variant is selected from the serialized `entity_type` field, allowing a
/// mixed dataset to be deserialized into one collection.
#[derive(Debug, Clone, PartialEq)]
pub enum Entity {
    Function(FunctionEntity),
    Method(MethodEntity),
    MiniNotationOperator(MiniNotationEntity),
    MiniNotationConstruct(MiniNotationEntity),
    Package(PackageEntity),
    Audio(AudioEntity),
    MusicTheory(MusicTheoryEntity),
    Concept(BasicEntity),
    Example(ExampleEntity),
}

impl Serialize for Entity {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Function(e) => e.serialize(serializer),
            Self::Method(e) => e.serialize(serializer),
            Self::MiniNotationOperator(e) => e.serialize(serializer),
            Self::MiniNotationConstruct(e) => e.serialize(serializer),
            Self::Package(e) => e.serialize(serializer),
            Self::Audio(e) => e.serialize(serializer),
            Self::MusicTheory(e) => e.serialize(serializer),
            Self::Concept(e) => e.serialize(serializer),
            Self::Example(e) => e.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Entity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        let entity_type = value
            .get("entity_type")
            .and_then(Value::as_str)
            .ok_or_else(|| D::Error::custom("missing entity_type"))?;

        match entity_type {
            "function" => serde_json::from_value(value)
                .map(Self::Function)
                .map_err(D::Error::custom),
            "method" => serde_json::from_value(value)
                .map(Self::Method)
                .map_err(D::Error::custom),
            "mini_notation_operator" => serde_json::from_value(value)
                .map(Self::MiniNotationOperator)
                .map_err(D::Error::custom),
            "mini_notation_construct" => serde_json::from_value(value)
                .map(Self::MiniNotationConstruct)
                .map_err(D::Error::custom),
            "package" | "module" | "protocol" | "output_backend" => {
                serde_json::from_value(value)
                    .map(Self::Package)
                    .map_err(D::Error::custom)
            }
            "synthesizer" | "oscillator" | "instrument" | "sample" | "sample_bank" | "effect"
            | "filter" | "envelope" | "modulator" => serde_json::from_value(value)
                .map(Self::Audio)
                .map_err(D::Error::custom),
            "note" | "scale" | "chord" | "interval" | "voicing" | "tuning_system" => {
                serde_json::from_value(value)
                    .map(Self::MusicTheory)
                    .map_err(D::Error::custom)
            }
            "concept" => serde_json::from_value(value)
                .map(Self::Concept)
                .map_err(D::Error::custom),
            "example" => serde_json::from_value(value)
                .map(Self::Example)
                .map_err(D::Error::custom),
            other => Err(D::Error::custom(format!("unsupported entity_type: {other}"))),
        }
    }
}

impl Entity {
    /// Shared metadata for this entity.
    pub fn common(&self) -> &EntityCommon {
        match self {
            Self::Function(e) => &e.common,
            Self::Method(e) => &e.common,
            Self::MiniNotationOperator(e) => &e.common,
            Self::MiniNotationConstruct(e) => &e.common,
            Self::Package(e) => &e.common,
            Self::Audio(e) => &e.common,
            Self::MusicTheory(e) => &e.common,
            Self::Concept(e) => &e.common,
            Self::Example(e) => &e.common,
        }
    }

    /// Canonical entity ID.
    pub fn id(&self) -> &str {
        self.common().id.as_str()
    }
}
