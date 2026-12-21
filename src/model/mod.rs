//! Canonical Strudel Atlas knowledge model.
//!
//! Shared metadata and domain-specific entity records are exposed here.
//! A union `Entity` type is deferred until the dataset loader needs one.

mod common;
mod domain;
mod entity;
mod id;
mod source;
mod version;

pub use common::{EntityCommon, EntityType, RelationshipRef, RelationshipType, VerificationStatus};
pub use domain::{
    Associativity, AudioEntity, BasicEntity, Complexity, Example, ExampleEntity, FunctionDetails,
    FunctionEntity, InvocationKind, MaintenanceStatus, MethodEntity, MiniNotationEntity,
    MusicTheoryEntity, PackageEntity, Parameter, ParserMapping, RecipeEntity,
};
pub use entity::{Entity, GenericEntity};
pub use id::{EntityId, EntityIdError};
pub use source::{RetrievalInfo, SourceId, SourceIdError, SourceRecord, SourceRef, SourceType};
pub use version::{
    BehaviorChange, CompatibilityInfo, SignatureChange, VersionMetadata, VersionString,
};
