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
