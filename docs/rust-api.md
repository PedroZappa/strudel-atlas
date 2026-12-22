# Rust library API

## Purpose

The Rust library is the primary programmatic interface to Atlas.

It must provide:

- Dataset loading.
- Dataset validation.
- Entity lookup.
- Search.
- Alias resolution.
- Relationship retrieval.
- Filtering.
- Version-aware queries.
- Export access.

## Public API

The API must be intentionally designed.

Possible API capabilities:

    Atlas::open(...)
    Atlas::from_dataset(...)
    Atlas::get(...)
    Atlas::search(...)
    Atlas::resolve_alias(...)
    Atlas::related(...)
    Atlas::by_package(...)
    Atlas::by_category(...)
    Atlas::validate(...)
    Atlas::export(...)

These names are illustrative. The actual API must be designed according to Rust idioms, usability and compatibility.

## API requirements

- Explicit error types.
- Predictable result types.
- No hidden network requests.
- No implicit dataset mutation.
- No arbitrary code execution.
- Clear loading behavior.
- Stable IDs.
- Well-defined filtering.
- Deterministic queries.
- Documented public interfaces.

## Dataset loading

Support loading canonical data from a local directory or packaged dataset.

The initial implementation should not require a network connection.

Network access belongs to ingestion and synchronization, not ordinary query operations.

## Error handling

Use explicit, meaningful error types.

Errors should distinguish:

- Dataset not found.
- Dataset loading failure.
- Invalid JSON.
- Schema failure.
- Missing entity.
- Invalid query.
- Search/index failure.
- Unsupported version.
- Validation failure.

Do not panic for ordinary user-facing failures.

Avoid swallowing errors or returning misleading empty results.

## Implemented API

For crates.io consumers, `embedded-data` is enabled by default: call `embedded::open()` (or parse `embedded::DATASET_JSON`) so the published crate works without a runtime `data/` directory. `embedded::open()` populates the source catalog and manifest through `Atlas::from_json_with_metadata`; set `default-features = false` to omit the embedded artifacts. All public library items are documented and checked with `#![deny(missing_docs)]`, `#![deny(rustdoc::broken_intra_doc_links)]` and `#![warn(clippy::missing_errors_doc)]`.

The current crate exposes `Atlas::open(root)` for a directory-backed dataset and `Atlas::from_json(json)` / `Atlas::from_entities(entities)` for embedded or already-loaded entities. In-memory instances support the same ID, alias, relationship, filter and search queries, but have an empty source catalog, an empty manifest and no domain index. `model::Entity::Generic(GenericEntity)` is the forward-compatible fallback for declared types without a dedicated variant; `GenericEntity::raw()` returns the original record. Exports are available as `export::{full_json, compact_json, entity_json, markdown, dataset_metadata, source_catalog}`. Dataset validation is available as `validation::validate_dataset(&Atlas)`. With the `embedded-data` feature, `embedded::{DATASET_JSON, SOURCES_JSON, MANIFEST_JSON}` and `embedded::open()` expose the committed artifacts without a runtime data root. Version-aware queries remain unimplemented; the intended API above is otherwise the design target.
