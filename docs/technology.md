# Technology requirements

## Language

Use stable Rust.

Use the current stable Rust toolchain available during development.

Do not use nightly-only features unless a documented requirement justifies them.

## Data format

JSON is the canonical machine-readable knowledge format.

The data model must remain language-independent.

## Schema validation

Use JSON Schema to formally describe canonical entity records and relevant dataset structures.

Schemas must be versioned.

Schema changes must be deliberate and validated against existing data.

Resolved decision: Serde typed deserialization is runtime validation; JSON Schema files are published contracts and CI/external validation artifacts. No runtime `jsonschema` dependency is planned. See [ADR-0002](decisions/0002-runtime-schema-validation.md) and [ADR-0008](decisions/0008-initial-dependency-set.md).

## Serialization

Use Serde for serialization and deserialization.

Prefer explicit and understandable serialization behavior.

Do not expose implementation-specific Rust representations as the canonical JSON contract without reviewing their compatibility implications.

## CLI

Implement a standalone command-line interface using an appropriate Rust CLI framework.

The CLI must be able to operate against the locally available Atlas dataset without requiring a network connection.

## Search

Implement local structured search.

Start with deterministic search mechanisms:

- Exact lookup.
- Alias lookup.
- Prefix search.
- Case-insensitive matching.
- Fuzzy matching.
- Category filtering.
- Package filtering.
- Entity-type filtering.
- Relationship lookup.

Do not introduce embeddings, external search services or vector databases in the initial implementation.

## Storage

Use a version-controlled file-based knowledge repository.

Do not introduce SQLite, PostgreSQL, Redis or other database infrastructure initially.

The architecture may support future alternative storage backends, but no database abstraction should be created without a concrete use case.

## Dependencies

Prefer a small, well-maintained dependency set.

Evaluate each dependency for:

- Necessity.
- Maintenance status.
- Licensing.
- Security.
- Complexity.
- Compatibility.
- Compilation cost.
- Runtime cost.

Do not add dependencies without justification.

Installing new dependencies requires approval under the project's permission policy.

Approved initial set: `serde`, `serde_json`, `thiserror`, `clap` for the CLI, and `clap_complete` for generated shell completions. See [ADR-0008](decisions/0008-initial-dependency-set.md).
