//! Canonical Strudel Atlas knowledge model.
//!
//! Phase 1 currently provides the shared metadata carried by every entity.
//! Domain-specific entity records are added in later Phase 1 work.

mod common;

pub use common::{
    EntityCommon, EntityType, RelationshipRef, RelationshipType, SourceRef, SourceType,
    VerificationStatus,
};
