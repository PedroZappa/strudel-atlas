# Archived roadmap phases

Completed phases moved out of the active roadmap.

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

## Phase 12 — Ingestion pipeline

**Deliverable:** candidate ingestion and review workflow. Closed 2026-12-21.

- [x] Candidate directory convention under `candidates/`.
- [x] Candidate loader, normalization and duplicate detection in `src/ingestion`.
- [x] Explicit source retrieval helper; external content is never executed.
- [x] CLI inspection via `atlas candidates list`; full review workflow deferred.
- [x] Ingestion contract documented in `docs/ingestion.md`.

### Phase 12 acceptance criteria

- [x] Candidates are validated before promotion.
- [x] Provenance is preserved and conflicts are detectable.
- [x] Canonical data is not overwritten by ingestion.

---

## Phase 13 — Versioned datasets

**Deliverable:** dataset version metadata and snapshot comparison. Closed 2026-12-21, except the explicitly deferred query support.

- [x] `dataset_version` recorded in `data/manifest.json`.
- [x] Snapshot comparison via `maintenance::compare_datasets`.
- [ ] Version-aware query support remains deferred; version strings are opaque metadata.

### Phase 13 acceptance criteria

- [x] Snapshots can be compared reproducibly.
- [x] No version introduction or removal is inferred from ingestion.

---

## Phase 14 — Domain expansion

**Deliverable:** initial coverage of additional domains. Closed 2026-12-21.

- [x] Synthesis, effects and sample records.
- [x] Tonal and xenharmonic records.
- [x] Protocol and output-backend records.

### Phase 14 acceptance criteria

- [x] New domains conform to schemas and carry provenance.
- [x] Dataset validation passes after each addition.

---

## Phase 15 — Performance and polish

**Deliverable:** measured baselines and CLI completion support. Closed 2026-12-21.

- [x] Loading and search benchmarks on the 91-entity dataset.
- [x] Performance budgets recorded in `docs/roadmap-archive.md` and tests.
- [x] Shell completion generation via `atlas completions <shell>`.

### Phase 15 acceptance criteria

- [x] Baselines measured before budgets were set.
- [x] Deterministic search retained; no embeddings introduced.

---

## Phase 16 — Consumer readiness

**Deliverable:** stable, attributable artifacts for external consumers. Closed 2026-12-21.

- [x] AGPL-3.0-or-later `LICENSE`, Cargo license metadata and README (`91075fa`).
- [x] 14 verified source records with URLs, versions, licenses and attribution (`0967b9f`).
- [x] Package `upstream_version` preserved through model, schema and exports.
- [x] Deterministic export metadata and source-catalog sidecars; `make generate` (`37397e8`).
- [x] In-memory Atlas constructors `from_json` and `from_entities`.
- [x] All Clippy lints cleared; full `make verify` gate passes.

### Phase 16 acceptance criteria

- [x] Exports are reproducible and version-stamped.
- [x] Consumers can query without a runtime data root.
- [x] Formatting, lint, type-check and all tests pass locally.

---

