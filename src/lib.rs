//! Structured, searchable reference knowledge for the [Strudel](https://strudel.cc/) ecosystem.
//!
//! Atlas is one canonical knowledge source consumed by many tools: a Rust
//! library, a standalone CLI, and language-independent JSON exports. It owns
//! entity descriptions, parameters, aliases, relationships, provenance,
//! verification status and version metadata. It does not execute Strudel code,
//! parse source files or implement editor UI; all queries work offline.
//!
//! # Dataset access
//!
//! - [`Atlas::open`] reads a checkout containing `data/` and `sources/`.
//! - [`Atlas::from_json`] and [`Atlas::from_entities`] build in-memory indexes
//!   from an exported dataset or Rust values. In-memory instances have no
//!   source catalog, manifest or domain index.
//! - With the `embedded-data` feature, `embedded::open()` and the constants in
//!   `embedded` provide the committed dataset, source catalog and manifest as
//!   compile-time data for standalone consumers.
//!
//! # Modules
//!
//! - [`model`]: canonical entity types, stable IDs, sources and version metadata.
//! - [`search`]: deterministic exact, alias, prefix, fuzzy and symbol search.
//! - [`validation`]: read-only dataset checks and validation reports.
//! - [`export`]: deterministic JSON and Markdown exports.
//! - [`ingestion`]: untrusted-input normalization and candidate review helpers.
//! - [`maintenance`]: dataset comparison and upstream change reporting.
//! - [`text`]: plain-text sanitization for untrusted prose and display output.
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![warn(clippy::missing_errors_doc)]

pub mod atlas;
#[cfg(feature = "embedded-data")]
pub mod embedded;
pub mod export;
pub mod ingestion;
pub mod maintenance;
pub mod model;
pub mod search;
pub mod text;
pub mod validation;

pub use atlas::{Atlas, AtlasError};
pub use search::{SearchFilters, SearchResult};
