//! Strudel Atlas reference knowledge library.
//!
//! The canonical knowledge model is exposed through [`model`]. Dataset loading,
//! validation, search, export and CLI APIs are planned but not implemented yet.

pub mod atlas;
#[cfg(feature = "embedded-data")]
pub mod embedded;
pub mod export;
pub mod ingestion;
pub mod maintenance;
pub mod model;
pub mod search;
pub mod validation;

pub use atlas::{Atlas, AtlasError};
pub use search::{SearchFilters, SearchResult};
