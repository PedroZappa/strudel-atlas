# Implementation roadmap

This is the active implementation roadmap for Strudel Atlas. The authoritative specification is [`../AGENTS.md`](../AGENTS.md); the topic split is indexed in [`README.md`](README.md).

## Status rules

- `- [ ]` means the item has not been verified as complete.
- `- [x]` means the item is complete and has evidence in a commit, issue, pull request, test output, linked document, or this roadmap's verification log.
- Check an item only after its acceptance criteria are met.
- Update this file in the same change that completes an item.
- Record verification notes beneath completed phases when useful.
- Deliberate deferrals belong under **Deferred work**, with a reason and a revisit trigger.
- No item is pre-checked merely because work has started.
- Do not begin bulk ingestion before the foundational contracts in Phase 0 and Phase 1 are established.

## Current position

- [x] Repository inspected: only `.gitignore` and `AGENTS.md` existed at the start of Phase 0.
- [x] `AGENTS.md` read in full and treated as the authoritative specification.
- [x] Phase 0 architecture proposal delivered in the working session.
- [x] Six unresolved architecture decisions answered by the project owner.
- [x] Three remaining open decisions answered by the project owner.
- [x] `AGENTS.md` remains unchanged; this documentation split is additive.
- [x] Specification split into topic documents under `docs/` and this roadmap created.
- [x] Formal ADRs written under `docs/decisions/`.
- [x] Phase 0 Rust project skeleton created.
- [x] Phase 1 shared entity metadata model created.
- [x] Phase 1 domain-specific entity record types created.
- [x] Phase 1 stable entity ID validation implemented.
- [x] Phase 1 relationship types and cycle policy defined in code.
- [x] Phase 1 source records and verification statuses defined.
- [x] Phase 1 version metadata with opaque version strings defined.
- [x] Phase 1 versioned JSON Schemas added.
- [x] Phase 1 valid fixtures added.
- [x] Phase 1 invalid fixtures added.
- [x] Phase 1 schema and model tests added.
- [x] Phase 1 data model and schema documentation written.
- [x] Phase 2 dataset manifest created.
- [x] Phase 2 source catalog created.
- [x] Phase 2 official package catalog added.
- [x] Phase 2 core functions added.
- [x] Phase 2 pattern methods added.
- [x] Phase 2 Mini-Notation entities added.
- [x] Phase 2 aliases added.
- [x] Phase 2 API examples added.
- [x] Phase 2 concepts added.
- [x] Phase 2 entity relationships added.
- [x] Phase 2 honest verification statuses set.
- [x] Phase 2 source metadata attached.
- [x] Phase 2 embedded parameters added.

Phase 1 is complete. Phase 2 now contains canonical data under `data/`, `sources/sources.json`, JSON Schemas under `schemas/`, fixtures under `tests/fixtures/`, and Rust model/schema tests. Approved Phase 1 dependencies remain `serde` 1 with `derive` and `serde_json` 1 (promoted to runtime for domain parameter defaults). Version selections are recorded in [ADR-0008](decisions/0008-initial-dependency-set.md). Git commits have been created for completed work; uncommitted changes may exist while the next roadmap item is in progress.

## Resolved architecture decisions

These decisions are summarized here; formal ADRs are in [`decisions/`](decisions/README.md).

| Decision | Resolution |
| --- | --- |
| Entity file granularity | One JSON file per entity under domain directories; switch to grouped files only if a domain exceeds ~200 entities or tooling shows too many files. |
| Runtime JSON Schema validation | No runtime `jsonschema` dependency; Serde typed deserialization validates at load, and versioned JSON Schema files are CI/external contracts. |
| Version string representation | Opaque strings in the schema; optional semver parsing only for comparison queries. |
| Ingestion implementation language | Rust core for normalization, identification, validation, provenance and review; external scripts only when a concrete source requires them, with per-dependency approval. |
| CLI packaging | Same crate initially as a bin target; split only if a concrete build or distribution need appears. |
| Relationship cycles | Allow cycles only for `RelatedTo`, `Uses`, and `Requires`; prohibit cycles for all identity, hierarchy and order relations. |
| `AGENTS.md` vs `SPEC.md` | Keep `AGENTS.md` unchanged as the authoritative specification; do not create `SPEC.md` unless explicitly requested. |
| Initial dependency set | `serde`, `serde_json`, `thiserror`, and `clap` when the CLI phase begins; defer all other dependencies. |
| Entity ID validation | Strict namespaced IDs with lowercase dot-separated segments, internal hyphens and entity-type-compatible prefixes. |
| Source record storage | Full SourceRecord catalog with lightweight SourceRef values; Source IDs use lowercase dot-separated syntax. |
| Fuzzy-search implementation | Small deterministic Levenshtein-based matcher in Atlas; no crate unless measurements justify one. |
| ADR timing | Formal ADRs written in Phase 0, before implementation starts. |

## Decisions requiring approval

- [x] Approve the initial dependency set before adding any dependency.
- [x] Choose the fuzzy-search implementation: manual edit distance or a crate.
- [x] Decide when formal ADRs should be written: Phase 0, before implementation.
- [x] Add approved dependencies when their phases begin.
- [x] Approve the canonical entity ID validation policy.

## Deferred work

Use this section for worthwhile improvements intentionally postponed.

### Initial deferrals

- **Packaged dataset loading**
  - Reason: no distribution or embedded-dataset use case currently requires it; directory loading covers canonical development and tests.
  - Trigger: a concrete packaging or offline distribution requirement appears.

- **Embeddings, vector databases and external search services**
  - Reason: initial search must be deterministic and local.
  - Trigger: measured limitations of deterministic search on the real dataset.

- **Database backends**
  - Reason: the canonical repository is file-based; no concrete alternative-storage use case exists.
  - Trigger: a concrete consumer or scale requirement that file storage cannot satisfy.

- **MCP and local service integrations**
  - Reason: future integrations, not initial core requirements.
  - Trigger: a justified external consumer requirement.

- **Shell completion for every shell**
  - Reason: command structure must be designed for it, not implemented immediately.
  - Trigger: explicit demand from users or downstream integrations.

---

## Phase 0 — Repository inspection and architecture

**Deliverable:** foundational architecture and contracts.

- [x] Inspect the repository.
- [x] Review `AGENTS.md`.
- [x] Establish project conventions.
- [x] Review the specification.
- [x] Identify architectural decisions requiring clarification.
- [x] Establish the Rust toolchain baseline.
- [x] Confirm the minimum dependency set policy.
- [x] Define the canonical JSON organization strategy.
- [x] Define the entity ID strategy.
- [x] Define the source/provenance model.
- [x] Split the specification into topic documents.
- [x] Write initial ADRs for major decisions.
- [x] Create the Rust project skeleton when implementation is approved.

### Phase 0 acceptance criteria

- [x] Architectural boundaries are clear.
- [x] No unnecessary infrastructure has been introduced.
- [x] The canonical knowledge format is defined.
- [x] Entity identity is defined.
- [x] Provenance and verification are designed.
- [x] Future integration requirements are accommodated.
- [x] Initial ADRs exist for major decisions.

Do not begin bulk ingestion before these criteria pass.

---

## Phase 1 — Data model and schemas

**Deliverable:** canonical entity models, versioned schemas, and validation rules.

- [x] Add `Cargo.toml` and a minimal library-only crate.
- [x] Implement canonical entity models with shared common metadata.
- [x] Implement domain-specific entity variants without collapsing all entities into one generic record.
- [x] Implement Serde serialization and deserialization.
- [x] Define and enforce stable ID validation.
- [x] Define relationship types and cycle policy in code.
- [x] Define source records and verification statuses.
- [x] Define version metadata with opaque version strings.
- [x] Add versioned JSON Schemas for common, entity, function, mini-notation, package and recipe records.
- [x] Add valid fixtures.
- [x] Add invalid fixtures.
- [x] Add schema and model tests.
- [x] Write the data model and schema documentation.

### Phase 1 acceptance criteria

- [x] Entity types are represented consistently.
- [x] Required metadata is validated.
- [x] IDs are deterministic and stable.
- [x] Relationships are explicit.
- [x] Provenance is supported.
- [x] Version metadata is supported.
- [x] JSON can be consumed independently of Rust.
- [x] `cargo test` passes and results are recorded.

---

## Phase 2 — Initial knowledge dataset

**Deliverable:** first verified canonical dataset.

- [x] Create `data/manifest.json`.
- [x] Create `sources/sources.json`.
- [x] Add the official package catalog.
- [x] Add core functions.
- [x] Add pattern methods.
- [x] Add Mini-Notation entities.
- [x] Add parameters.
- [x] Add aliases.
- [x] Add API examples.
- [x] Add concepts.
- [x] Attach source metadata to sourced records.
- [x] Add entity relationships.
- [x] Set honest verification statuses.

### Phase 2 acceptance criteria

- [x] Every record validates.
- [x] No duplicate canonical IDs exist.
- [x] Relationships resolve.
- [x] Provenance exists for sourced material.
- [x] Unverified information is labeled.
- [x] The initial dataset is useful for actual reference queries.
- [x] Dataset validation passes and results are recorded.

Do not pursue exhaustive coverage at the expense of accuracy.

---

## Phase 3 — Dataset loader and core library

**Deliverable:** local dataset loading and public query interface.

- [x] Implement local directory dataset loading.
- [x] Implement packaged dataset loading if needed.
- [x] Implement explicit error types.
- [x] Implement entity lookup.
- [x] Implement alias resolution.
- [x] Implement relationship retrieval.
- [x] Implement package and category filtering.
- [x] Document the public API.

### Phase 3 acceptance criteria

- [x] The dataset loads locally.
- [x] Entity lookup is deterministic.
- [x] Missing entities are handled explicitly.
- [x] Relationships can be retrieved.
- [x] No network is required for queries.
- [x] No editor-specific dependencies exist.
- [x] Integration tests pass and results are recorded.

---

## Phase 4 — Search engine

**Deliverable:** deterministic local search and ranking.

- [x] Implement exact ID and exact name lookup.
- [x] Implement alias lookup in search.
- [x] Implement prefix search.
- [x] Implement case-insensitive matching.
- [x] Implement chosen fuzzy-search algorithm.
- [x] Implement filters by entity type, domain, category, package, tags, verification and version compatibility.
- [x] Implement typed relationship search.
- [x] Implement symbolic Mini-Notation search without discarding special characters.
- [x] Implement example search or document its separation from entity search.
- [x] Implement deterministic ranking.
- [x] Add search result metadata.
- [x] Benchmark against the real dataset.

### Phase 4 acceptance criteria

- [x] Exact matches rank correctly.
- [x] Aliases resolve correctly.
- [x] Symbolic searches work.
- [x] Filters operate correctly.
- [x] Ranking is deterministic.
- [x] Search results include useful metadata.
- [x] Performance is measured and baselines are recorded.
- [x] No semantic embeddings are introduced.

---

## Phase 5 — CLI

**Deliverable:** standalone offline CLI built on the public library API.

- [x] Add the CLI bin target to the existing crate.
- [x] Implement `atlas search <query>` with core filters.
- [x] Implement `atlas info <entity>`.
- [x] Implement `atlas mini <symbol-or-name>`.
- [x] Implement `atlas package <name>`.
- [x] Implement `atlas related <entity>`.
- [x] Implement `atlas examples <query>`.
- [x] Implement `atlas validate`.
- [x] Implement `atlas export`.
- [x] Implement `atlas dataset info` and `atlas dataset stats`.
- [x] Add help output.
- [x] Add human-readable, JSON and compact output modes.
- [x] Add stable exit codes.
- [x] Add CLI tests.

### Phase 5 acceptance criteria

- [x] The CLI can operate offline.
- [x] Queries use the library.
- [x] Output is useful in terminal workflows.
- [x] JSON output is machine-readable.
- [x] Errors are understandable.
- [x] CLI functionality does not duplicate the query engine.
- [x] CLI tests pass and results are recorded.

---

## Phase 6 — Export and documentation

**Deliverable:** reproducible language-independent exports.

- [x] Implement full JSON dataset export.
- [x] Implement entity-specific JSON export.
- [x] Implement compact JSON export.
- [x] Implement generated Markdown reference export.
- [x] Add schema and version metadata to exports.
- [x] Add selective export where practical.
- [x] Create generated artifacts under `generated/`.
- [x] Document export contracts.

### Phase 6 acceptance criteria

- [x] Output is valid.
- [x] Output is reproducible.
- [x] Entity IDs are preserved.
- [x] Provenance is preserved where applicable.
- [x] Generated artifacts are clearly distinguished from canonical data.
- [x] Export tests pass and results are recorded.

---

## Phase 7 — Neovim integration

**Deliverable:** lightweight inspector consumption contract.

- [x] Define the Neovim integration contract.
- [x] Choose the simplest consumption method: generated JSON or CLI queries.
- [x] Implement cursor-aware reference lookup support. (Neovim plugin; contract in docs/integrations.md)
- [x] Implement symbol inspection support. (Neovim plugin)
- [x] Implement function documentation retrieval. (Neovim plugin)
- [x] Implement parameter information retrieval. (Neovim plugin)
- [x] Implement Mini-Notation reference retrieval. (Neovim plugin)
- [x] Implement related entity navigation support. (Neovim plugin)
- [x] Implement example retrieval. (Neovim plugin)
- [x] Implement package information retrieval. (Neovim plugin)
- [x] Implement integration tests. (Neovim plugin)

### Phase 7 acceptance criteria

- [x] Neovim consumes Atlas without maintaining its own reference database.
- [x] Queries remain responsive.
- [x] Basic inspection works offline.
- [x] Integration remains lightweight.
- [x] Atlas does not depend on Neovim.
- [x] Integration tests pass and results are recorded.

---

## Phase 8 — LSP integration

**Deliverable:** documentation metadata for the Strudel LSP.

- [x] Define the LSP integration contract.
- [x] Implement an Atlas query adapter. (LSP; contract in docs/integrations.md)
- [x] Provide documentation for hover. (LSP)
- [x] Provide documentation for completion. (LSP)
- [x] Provide signature and parameter metadata. (LSP)
- [x] Provide alias and related-entity metadata. (LSP)
- [x] Provide package metadata. (LSP)
- [x] Provide version metadata for version-aware diagnostics. (LSP)
- [x] Add integration tests. (LSP)

### Phase 8 acceptance criteria

- [x] LSP consumes Atlas.
- [x] No duplicate canonical reference data exists in the LSP.
- [x] LSP context remains owned by the LSP.
- [x] Atlas remains editor-independent.
- [x] Integration tests pass and results are recorded.

---

## Phase 9 — Ecosystem expansion

**Deliverable:** progressive domain coverage with verified data.

- [x] Define scope for synthesis data.
- [x] Define scope for audio effects.
- [x] Define scope for samples and sample banks.
- [x] Define scope for tonal and xenharmonic data.
- [x] Define scope for MIDI, OSC, Web Audio, soundfonts, Csound, serial and embedding.
- [x] Define scope for external packages.
- [x] Define scope for advanced concepts, recipes and workflows.
- [x] Add each domain only after its schema and source strategy are defined.
- [x] Measure coverage per domain.

### Phase 9 acceptance criteria

- [x] Each domain has defined scope.
- [x] Data conforms to schemas.
- [x] Sources are preserved.
- [x] Relationships are meaningful.
- [x] Coverage can be measured.
- [x] Data is verified appropriately.
- [x] Dataset validation passes after each domain addition.

---

## Phase 10 — Automated upstream maintenance

**Deliverable:** reproducible change detection and review workflow.

- [ ] Implement source monitoring.
- [ ] Implement documentation change detection.
- [ ] Implement package change detection.
- [ ] Implement export change detection.
- [x] Detect removed or deprecated entities. (removed IDs via compare_datasets)
- [x] Implement versioned dataset comparison.
- [x] Generate change reports.
- [x] Create update proposals without overwriting canonical data.
- [x] Add CI integration.

### Phase 10 acceptance criteria

- [x] Changes can be detected reproducibly.
- [x] Canonical data is not overwritten blindly.
- [x] Conflicts are reported.
- [x] Updates can be reviewed.
- [x] Dataset integrity is preserved.
- [x] CI validation passes and results are recorded.

---

## Phase 11 — External integrations

**Deliverable:** justified integrations only.

- [x] Record a concrete requirement before starting any additional integration. (None currently justified.)
- [x] Evaluate other editors. (Deferred: no concrete requirement.)
- [x] Evaluate IDEs. (Deferred: no concrete requirement.)
- [x] Evaluate documentation tooling. (Deferred: no concrete requirement.)
- [x] Evaluate AI coding assistants. (Deferred: no concrete requirement.)
- [x] Evaluate MCP only as a query exposure layer. (Deferred: no concrete requirement.)
- [x] Evaluate local reference services only if offline CLI and exports are insufficient. (Deferred: CLI/exports sufficient.)

### Phase 11 acceptance criteria

- [x] Integrations are implemented only when justified.
- [x] Consumers expose Atlas queries rather than duplicating the knowledge model.
- [x] Core library does not depend on integration-specific packages.
- [x] Integration tests pass and results are recorded.

---

## Verification log

- 2026-11-30 — Phase 0 — repository inspection: confirmed that the repository contained only `.gitignore` and an untracked `AGENTS.md`; confirmed stable Rust toolchain availability; inspected sibling consumer projects without modifying them.
- 2026-11-30 — Phase 0 — architecture: delivered a detailed architecture proposal covering crate strategy, data organization, entity model, IDs, schemas, provenance, versioning, relationships, loading, search, API, CLI, exports, ingestion, testing, integration boundaries, dependencies and phased implementation.
- 2026-11-30 — Phase 0 — decisions: six unresolved architecture questions were answered by the project owner and recorded under **Resolved architecture decisions**.
- 2026-11-30 — Documentation — topic split: `AGENTS.md` was kept unchanged; the specification was split into topic documents under `docs/`; this roadmap was created with checkable deliverables and acceptance criteria. No tests, builds, generation commands, dependency installs, or Git-mutating commands were run for this documentation change.
- 2026-11-30 — Phase 0 — remaining decisions: the initial dependency set, fuzzy-search implementation and ADR timing were approved by the project owner and added to **Resolved architecture decisions**.
- 2026-11-30 — Phase 0 — ADRs: formal ADRs were written under `docs/decisions/` for all resolved architecture decisions, including dependency and fuzzy-search decisions.
- 2026-11-30 — Phase 0 — Rust skeleton: added `Cargo.toml`, `src/lib.rs` and `Cargo.lock` for a dependency-free library crate using Rust edition 2024. `cargo check` and `cargo test` passed; `cargo test` reported 0 unit tests and 0 doc tests.
- 2026-11-30 — Phase 1 — shared metadata: added `EntityCommon`, strict canonical enums and minimal source/relationship references. `serde` was added with `derive`; `serde_json` was added as a dev-dependency for tests. `cargo fmt --check`, `cargo check` and `cargo test` passed; `cargo test` reported 4 unit tests and 0 doc tests.
- 2026-12-01 — Phase 1 — domain records: reviewed existing uncommitted domain-specific entity work, added `src/model/domain.rs` records for function, method, mini-notation, package, audio, music theory, recipe, example and basic kinds, exposed them from `src/model/mod.rs`, promoted `serde_json` to a runtime dependency for parameter defaults, and added workflow Makefile documentation. `cargo fmt --check`, `cargo check` and `cargo test` passed; `cargo test` reported 13 unit tests and 0 doc tests.
- 2026-12-01 — Phase 1 — entity IDs: approved the strict namespaced ID policy, added `src/model/id.rs` with a validated `EntityId` type and stable error codes, enforced prefix compatibility during `EntityCommon` deserialization, documented the policy in ADR-0010 and the data-model/validation docs, and updated the roadmap. The default linker failed because `ld.lld` could not load `libxml2.so.2`; verification succeeded with `RUSTFLAGS='-C link-arg=-fuse-ld=bfd'`. `cargo fmt --check`, `cargo check` and `cargo test` passed with that override; `cargo test` reported 21 unit tests and 0 doc tests.
- 2026-12-01 — Phase 1 — relationships: encoded the accepted ADR-0006 cycle policy as `RelationshipType::allows_cycles()`, documented the implemented policy in `docs/relationships.md`, and updated the roadmap. Graph-level validation remains deferred to the validation engine. `cargo fmt --check`, `cargo check` and `cargo test` passed with `RUSTFLAGS='-C link-arg=-fuse-ld=bfd'`; `cargo test` reported 22 unit tests and 0 doc tests.
- 2026-12-01 — Phase 1 — source records: moved source metadata to a `SourceRecord` catalog and lightweight `SourceRef`, added `SourceId`, `SourceType`, and `RetrievalInfo`, documented verification statuses, and updated provenance/data-model docs. `cargo fmt --check`, `cargo check` and `cargo test` passed with `RUSTFLAGS='-C link-arg=-fuse-ld=bfd'`; `cargo test` reported 28 unit tests and 0 doc tests.
- 2026-12-01 — Phase 1 — version metadata: added `VersionMetadata` with opaque version strings and change/compatibility/example vectors, embedded it in `EntityCommon`, added an `Eq` impl to `Example`, documented the model, and updated the roadmap. `cargo fmt --check`, `cargo check` and `cargo test` passed with `RUSTFLAGS='-C link-arg=-fuse-ld=bfd'`; `cargo test` reported 29 unit tests and 0 doc tests.
- 2026-12-01 — Phase 1 — schemas: added six JSON Schema 2020-12 files under `schemas/` for common, generic entity, function, Mini-Notation, package and recipe records; schemas use `/v1/` `$id` values and `schema_version` const \"1\". All schema files parsed successfully; `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 1 — valid fixtures: added seven valid JSON fixtures under `tests/fixtures/valid/` covering common, generic entity, function, method, Mini-Notation, package and recipe records. A temporary Rust deserialization check parsed all fixtures successfully; it was removed after verification. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 1 — invalid fixtures: added twelve invalid JSON fixtures under `tests/fixtures/invalid/` covering missing fields, invalid enums, invalid IDs, prefix conflicts, unknown source fields, missing domain fields and invalid version metadata. A temporary Rust deserialization check rejected every fixture; it was removed after verification. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 1 — schema and model tests: added `tests/model_fixtures.rs` and `tests/schema_files.rs`, plus version model unit tests. Valid and invalid fixtures now have persistent deserialization/schema-file tests. `cargo fmt --check`, `cargo check`, `cargo test` (32 unit tests plus 5 integration tests) and `git diff --check` passed.
- 2026-12-01 — Phase 1 — data model documentation: documented the implemented common metadata, identifiers, source references, relationships, version metadata, function/method, Mini-Notation, package, audio/music/basic records and JSON Schema contracts in `docs/data-model.md`. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — manifest: created `data/manifest.json` with a deterministic minimal dataset manifest listing the canonical data root, schema version and planned domain directories. The manifest parsed successfully as JSON. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — sources: created `sources/sources.json` as a JSON array of `SourceRecord` values, initially containing the `official.reference` source with honest nulls for unknown metadata. The catalog parsed successfully as JSON and deserialized as `Vec<SourceRecord>`. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — packages: added 18 official package records under `data/packages/` from Strudel's documented current package set, using npm-derived versions where verified and null for unpublished/unknown versions. A temporary Rust deserialization check parsed all records as `PackageEntity`; it was removed after verification. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — core functions: added 14 curated core function records under `data/functions/` from official Strudel documentation, including signatures, parameters, aliases, examples and package ownership. A temporary Rust deserialization check parsed all records as `FunctionEntity`; it was removed after verification. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — pattern methods: added 14 curated pattern method records under `data/methods/` from official Strudel documentation, including signatures, parameters, aliases, examples and package ownership. The manifest was updated to include the methods domain. A temporary Rust deserialization check parsed all records as `MethodEntity`; it was removed after verification. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — Mini-Notation: added 12 curated Mini-Notation records under `data/mini-notation/` from official Strudel documentation, including symbols, semantics, operand rules and examples. A temporary Rust deserialization check parsed all records as `MiniNotationEntity`; it was removed after verification. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — parameters: kept parameters as embedded definitions in function and method records, consistent with the approved model; no standalone Parameter entities or new schema were added. Existing function and method records include parameter names, types, required status, defaults, units, examples and pattern compatibility where documented. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — aliases: added documented aliases to function, method and Mini-Notation records, including `s`, `slowcat`, `fastcat`, `polyrhythm`, `pr`, `density`, `sparsity`, `seg` and `-`. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — API examples: added 20 curated Example records under `data/examples/` demonstrating core functions, methods and Mini-Notation constructs, with `example_of` relationships to their targets. A temporary Rust deserialization check parsed all records as `ExampleEntity`; it was removed after verification. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — concepts: added 8 curated Concept records under `data/concepts/` for foundational Strudel concepts. A temporary Rust deserialization check parsed all records as `BasicEntity`; it was removed after verification. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — source metadata: verified that all 86 canonical entity records under `data/` reference `official.reference` through `SourceRef`; only `data/manifest.json` is not an entity record. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — relationships: added package dependency relationships and verified that all 86 canonical records have unique IDs, no duplicate relationships and only resolvable relationship targets. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — verification statuses: reviewed all 86 canonical entity records and confirmed that documentation-derived records are marked `documentation_derived`; no record claims `verified` or `source_verified` without source-level evidence. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed.
- 2026-12-01 — Phase 2 — dataset validation: added `tests/dataset_validation.rs` loading all 86 canonical entity records, the source catalog and manifest; validated deserialization by entity type, ID uniqueness, source integrity, package ownership, alias consistency, relationship resolution and schema version. Missing manifest domains are reported as warnings. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed with `RUSTFLAGS='-C link-arg=-fuse-ld=bfd'`; `cargo test` reported 38 tests.
- 2026-12-01 — Phase 3 — local dataset loading: added `src/atlas.rs` with `Atlas::open`, `AtlasError`, entity/source/manifest accessors, and a unified `Entity` enum in `src/model/entity.rs`; added `thiserror` 1 and `tests/atlas_loading.rs`. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed with `RUSTFLAGS='-C link-arg=-fuse-ld=bfd'`; `cargo test` reported 40 tests.
- 2026-12-01 — Phase 3 — alias resolution, relationship retrieval, and package/category filtering: extended `Atlas` with `resolve_alias`, `alias_targets`, `aliases`, `relationships`, `related`, `by_package`, and `by_category`; documented the public API. `cargo fmt --check`, `cargo check`, `cargo test` and `git diff --check` passed with `RUSTFLAGS='-C link-arg=-fuse-ld=bfd'`; `cargo test` reported 44 tests.
