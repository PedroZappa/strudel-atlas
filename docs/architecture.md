# Architecture and project structure

## Layered architecture

The system must follow a layered architecture.

    Upstream Sources
          |
          v
    Source Discovery
          |
          v
    Extraction
          |
          v
    Normalization
          |
          v
    Validation
          |
          v
    Canonical Knowledge Dataset
          |
          v
    Indexing and Query Engine
          |
          +----------------------+
          |          |           |
          v          v           v
       Rust API    CLI       Data Exports
          |          |           |
          +----------+------------+
                     |
                     v
               External Consumers
        Neovim / LSP / Parser / Formatter /
        AI Tools / Other Applications

## Architectural requirements

- Each layer must have a clearly defined responsibility.
- Data flow must be explicit.
- Canonical data must be independent of generated indexes.
- The query engine must be independent of CLI presentation.
- The library must not depend on editor-specific implementations.
- The CLI must consume the public library API.
- External consumers must not require Rust to consume JSON exports.
- No layer may silently redefine the responsibility of another layer.

## Initial architecture

Implement a modular Rust workspace only where module boundaries and independent compilation justify it.

Do not create a large number of crates merely for the appearance of modularity.

Initially, a single library crate with well-separated modules is acceptable. Split into additional crates when a concrete benefit is established, such as:

- Independent dependency management.
- A genuinely separate public interface.
- A different compilation or distribution requirement.
- A substantial isolated subsystem.

Resolved decision: the CLI lives in the same crate initially and is split only if a concrete build or distribution need appears. See [ADR-0005](decisions/0005-cli-packaging.md).

## Proposed initial project structure

Use a clean Rust project layout.

A proposed initial structure:

    strudel-atlas/
    |
    +-- AGENTS.md
    +-- SPEC.md
    +-- README.md
    +-- LICENSE
    +-- Cargo.toml
    +-- Cargo.lock
    |
    +-- schemas/
    |   +-- common.schema.json
    |   +-- entity.schema.json
    |   +-- function.schema.json
    |   +-- mini-notation.schema.json
    |   +-- package.schema.json
    |   +-- recipe.schema.json
    |
    +-- data/
    |   +-- manifest.json
    |   +-- functions/
    |   +-- mini-notation/
    |   +-- packages/
    |   +-- concepts/
    |   +-- synthesis/
    |   +-- effects/
    |   +-- tonal/
    |   +-- samples/
    |   +-- protocols/
    |   +-- recipes/
    |   +-- examples/
    |
    +-- sources/
    |   +-- sources.json
    |   +-- provenance/
    |
    +-- src/
    |   +-- lib.rs
    |   +-- error.rs
    |   +-- model/
    |   +-- dataset/
    |   +-- validation/
    |   +-- search/
    |   +-- relationships/
    |   +-- versioning/
    |   +-- ingestion/
    |   +-- export/
    |   +-- cli/
    |
    +-- tests/
    |   +-- unit/
    |   +-- integration/
    |   +-- fixtures/
    |   +-- dataset/
    |
    +-- docs/
    |   +-- architecture.md
    |   +-- data-model.md
    |   +-- ingestion.md
    |   +-- search.md
    |   +-- integrations.md
    |   +-- decisions/
    |
    +-- generated/
        +-- index.json
        +-- search-index.json
        +-- reference.md

This layout is a starting point.

Do not create every directory and module immediately.

Create components as they become part of the active implementation phase.

Avoid empty placeholder modules.

Avoid splitting the project into numerous crates without a demonstrated need.

### Implemented layout

The current crate has library modules `atlas`, `export`, `ingestion`, `maintenance`, `model`, `search` and `validation`, plus the `atlas` binary. Generated artifacts are `dataset.json`, `dataset.compact.json`, `dataset.meta.json`, `sources.json` and `reference.md`. Integration tests live as top-level files under `tests/`. The proposed layout above remains the specification; these are the components that actually exist.

## Architectural decisions

Use ADRs for meaningful architectural choices.

Examples of decisions worth documenting:

- Canonical JSON structure.
- Schema versioning.
- Entity ID policy.
- Dataset organization.
- Search ranking.
- Fuzzy search implementation.
- Dataset packaging.
- Export contracts.
- Version compatibility representation.
- Ingestion strategy.
- Consumer integration mechanisms.

ADRs must contain:

- Context.
- Decision.
- Alternatives.
- Rationale.
- Consequences.

Do not create ADRs for trivial implementation choices.
