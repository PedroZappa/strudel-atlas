use std::{error::Error, fmt};

use serde::{Deserialize, Deserializer, Serialize};

use super::common::EntityType;

/// Failure modes for canonical entity identifier validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityIdError {
    /// The identifier is empty.
    Empty,
    /// The identifier has fewer than two dot-separated segments.
    TooShort,
    /// A dot-separated segment is empty.
    EmptySegment {
        /// Zero-based index of the offending dot-separated segment.
        index: usize,
    },
    /// A segment does not start with a lowercase ASCII letter.
    InvalidSegmentStart {
        /// Zero-based index of the offending dot-separated segment.
        index: usize,
    },
    /// A segment contains a character outside the allowed set.
    InvalidCharacter {
        /// Zero-based index of the offending dot-separated segment.
        index: usize,
        /// The offending character.
        character: char,
    },
    /// A segment has an invalid leading, trailing or doubled hyphen.
    InvalidHyphen {
        /// Zero-based index of the offending dot-separated segment.
        index: usize,
    },
    /// The identifier has a prefix but no local name.
    MissingLocalName {
        /// The expected prefix.
        expected: &'static str,
    },
    /// The identifier prefix does not match the entity type.
    PrefixMismatch {
        /// The expected prefix.
        expected: &'static str,
        /// The prefix found in the identifier.
        actual: String,
    },
}

impl EntityIdError {
    /// Stable code suitable for structured validation reports.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Empty => "id.empty",
            Self::TooShort => "id.too_short",
            Self::EmptySegment { .. } => "id.empty_segment",
            Self::InvalidSegmentStart { .. } => "id.invalid_segment_start",
            Self::InvalidCharacter { .. } => "id.invalid_character",
            Self::InvalidHyphen { .. } => "id.invalid_hyphen",
            Self::MissingLocalName { .. } => "id.missing_local_name",
            Self::PrefixMismatch { .. } => "id.prefix_mismatch",
        }
    }
}

impl fmt::Display for EntityIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "entity ID must not be empty"),
            Self::TooShort => {
                write!(
                    f,
                    "entity ID must contain at least two dot-separated segments"
                )
            }
            Self::EmptySegment { index } => {
                write!(f, "entity ID segment {index} must not be empty")
            }
            Self::InvalidSegmentStart { index } => write!(
                f,
                "entity ID segment {index} must start with a lowercase ASCII letter"
            ),
            Self::InvalidCharacter { index, character } => write!(
                f,
                "entity ID segment {index} contains invalid character {character:?}; use lowercase ASCII letters, digits, dots or internal hyphens"
            ),
            Self::InvalidHyphen { index } => write!(
                f,
                "entity ID segment {index} must not start or end with a hyphen or contain consecutive hyphens"
            ),
            Self::MissingLocalName { expected } => {
                write!(
                    f,
                    "entity ID must include a local name after prefix {expected:?}"
                )
            }
            Self::PrefixMismatch { expected, actual } => write!(
                f,
                "entity ID prefix {actual:?} is not valid for this entity type; expected {expected:?}"
            ),
        }
    }
}

impl Error for EntityIdError {}

/// Validated canonical entity identifier.
///
/// The JSON representation is a string. Construction from arbitrary text is
/// fallible so invalid IDs cannot enter the model through deserialization or
/// ordinary Rust constructors.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct EntityId(String);

impl EntityId {
    /// Validate and wrap an identifier.
    ///
    /// # Errors
    ///
    /// Returns [`EntityIdError`] when the syntax is invalid.
    pub fn new(id: impl Into<String>) -> Result<Self, EntityIdError> {
        let id = id.into();
        validate_syntax(&id)?;
        Ok(Self(id))
    }

    /// Borrow the canonical string representation.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Required ID prefix for an entity type.
    ///
    /// Mini-Notation prefixes are intentionally domain-specific rather than
    /// derived mechanically from the serialized `EntityType` name.
    pub fn prefix_for(entity_type: EntityType) -> &'static str {
        match entity_type {
            EntityType::Function => "function",
            EntityType::Method => "method",
            EntityType::SyntaxConstruct => "syntax",
            EntityType::Operator => "operator",
            EntityType::Parameter => "parameter",
            EntityType::Type => "type",
            EntityType::Expression => "expression",
            EntityType::LanguageFeature => "language",
            EntityType::MiniNotationOperator => "operator.mini",
            EntityType::MiniNotationConstruct => "construct.mini",
            EntityType::PatternOperation => "pattern.operation",
            EntityType::PatternTransformation => "pattern.transformation",
            EntityType::TimingConstruct => "timing",
            EntityType::ConditionalConstruct => "conditional",
            EntityType::Package => "package",
            EntityType::Module => "module",
            EntityType::Integration => "integration",
            EntityType::Protocol => "protocol",
            EntityType::OutputBackend => "backend",
            EntityType::Synthesizer => "synth",
            EntityType::Oscillator => "oscillator",
            EntityType::Instrument => "instrument",
            EntityType::Sample => "sample",
            EntityType::SampleBank => "sample.bank",
            EntityType::Effect => "effect",
            EntityType::Filter => "filter",
            EntityType::Envelope => "envelope",
            EntityType::Modulator => "modulator",
            EntityType::Note => "note",
            EntityType::Scale => "scale",
            EntityType::Chord => "chord",
            EntityType::Interval => "interval",
            EntityType::Voicing => "voicing",
            EntityType::TuningSystem => "tuning",
            EntityType::Concept => "concept",
            EntityType::Technique => "technique",
            EntityType::Recipe => "recipe",
            EntityType::Example => "example",
            EntityType::Tutorial => "tutorial",
            EntityType::Workflow => "workflow",
        }
    }

    /// Validate both the ID syntax and its compatibility with an entity type.
    ///
    /// # Errors
    ///
    /// Returns [`EntityIdError`] when the syntax is invalid, the required prefix
    /// is absent, or the prefix does not match `entity_type`.
    pub fn validate_with_type(id: &str, entity_type: EntityType) -> Result<(), EntityIdError> {
        let candidate = Self::new(id)?;
        let expected = Self::prefix_for(entity_type);
        let expected_segments = expected.split('.').count();
        let segments = candidate.0.split('.').collect::<Vec<_>>();

        if segments.len() <= expected_segments {
            return Err(EntityIdError::MissingLocalName { expected });
        }

        let actual = segments[..expected_segments].join(".");
        if actual != expected {
            return Err(EntityIdError::PrefixMismatch { expected, actual });
        }

        Ok(())
    }
}

impl TryFrom<&str> for EntityId {
    type Error = EntityIdError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for EntityId {
    type Error = EntityIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for EntityId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

fn validate_syntax(id: &str) -> Result<(), EntityIdError> {
    if id.is_empty() {
        return Err(EntityIdError::Empty);
    }

    let segments = id.split('.').collect::<Vec<_>>();
    if segments.len() < 2 {
        return Err(EntityIdError::TooShort);
    }

    for (index, segment) in segments.iter().enumerate() {
        if segment.is_empty() {
            return Err(EntityIdError::EmptySegment { index });
        }

        if segment.starts_with('-') || segment.ends_with('-') || segment.contains("--") {
            return Err(EntityIdError::InvalidHyphen { index });
        }

        let first = segment.as_bytes()[0] as char;
        if !first.is_ascii_lowercase() {
            return Err(EntityIdError::InvalidSegmentStart { index });
        }

        for character in segment.chars() {
            if !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-') {
                return Err(EntityIdError::InvalidCharacter { index, character });
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn accepts_canonical_ids() {
        for id in [
            "function.jux",
            "operator.mini.euclidean",
            "recipe.generative-bassline",
            "sample.bank.foley-01",
        ] {
            EntityId::new(id).unwrap_or_else(|error| panic!("{id}: {error}"));
        }
    }

    #[test]
    fn rejects_invalid_id_syntax() {
        let cases = [
            ("", EntityIdError::Empty),
            ("jux", EntityIdError::TooShort),
            ("function..jux", EntityIdError::EmptySegment { index: 1 }),
            (
                "Function.jux",
                EntityIdError::InvalidSegmentStart { index: 0 },
            ),
            (
                "function.jux!",
                EntityIdError::InvalidCharacter {
                    index: 1,
                    character: '!',
                },
            ),
            (
                "function.jux_alias",
                EntityIdError::InvalidCharacter {
                    index: 1,
                    character: '_',
                },
            ),
            ("function.-jux", EntityIdError::InvalidHyphen { index: 1 }),
            ("function.jux-", EntityIdError::InvalidHyphen { index: 1 }),
            (
                "function.jux--alias",
                EntityIdError::InvalidHyphen { index: 1 },
            ),
        ];

        for (id, expected) in cases {
            assert_eq!(EntityId::new(id), Err(expected), "id: {id}");
        }
    }

    #[test]
    fn validates_prefix_against_entity_type() {
        EntityId::validate_with_type("function.jux", EntityType::Function).unwrap();
        EntityId::validate_with_type("operator.mini.euclidean", EntityType::MiniNotationOperator)
            .unwrap();
        EntityId::validate_with_type("sample.bank.foley-01", EntityType::SampleBank).unwrap();

        assert_eq!(
            EntityId::validate_with_type("function.jux", EntityType::Method),
            Err(EntityIdError::PrefixMismatch {
                expected: "method",
                actual: "function".to_owned(),
            })
        );
        assert_eq!(
            EntityId::validate_with_type("operator.mini", EntityType::MiniNotationOperator),
            Err(EntityIdError::MissingLocalName {
                expected: "operator.mini",
            })
        );
    }

    #[test]
    fn serializes_as_a_string() {
        let id = EntityId::new("function.jux").expect("valid ID");
        assert_eq!(
            serde_json::to_value(&id).expect("serializable"),
            json!("function.jux")
        );
    }

    #[test]
    fn rejects_invalid_id_during_deserialization() {
        assert!(serde_json::from_value::<EntityId>(json!("function.jux!")).is_err());
    }
}
