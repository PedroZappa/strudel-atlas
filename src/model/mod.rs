//! Canonical Strudel Atlas knowledge model.
//!
//! Shared metadata and domain-specific entity records are exposed here.
//! A union `Entity` type is deferred until the dataset loader needs one.

mod common;
mod domain;
mod id;

pub use common::{
    EntityCommon, EntityType, RelationshipRef, RelationshipType, SourceRef, SourceType,
    VerificationStatus,
};
pub use domain::{
    Associativity, AudioEntity, BasicEntity, Complexity, Example, ExampleEntity, FunctionDetails,
    FunctionEntity, InvocationKind, MaintenanceStatus, MethodEntity, MiniNotationEntity,
    MusicTheoryEntity, PackageEntity, Parameter, ParserMapping, RecipeEntity,
};
pub use id::{EntityId, EntityIdError};
