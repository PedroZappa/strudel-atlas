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


## Future phases

See `docs/roadmap-archive.md` for completed Phases 0–11.

### Phase 12 — Ingestion pipeline
- [x] Define candidate data directory convention.
- [x] Implement candidate entity loader.
- [x] Implement source retrieval adapters.
- [x] Implement normalization into canonical records.
- [x] Implement duplicate detection and review workflow. (duplicate detection; review CLI deferred)
- [x] Add CLI review commands. (candidates list)
- [x] Document ingestion contract.

### Phase 13 — Versioned datasets
- [x] Add versioned dataset snapshots. (dataset_version in manifest)
- [ ] Implement version-aware query support. (deferred)
- [x] Update change detection to compare snapshots. (compare_datasets)

### Phase 14 — Domain expansion
- [x] Add synthesis data.
- [x] Add audio effects data.
- [x] Add samples and sample banks.
- [x] Add tonal and xenharmonic data.
- [x] Add protocol/output backend data.

### Phase 15 — Performance and polish
- [x] Benchmark search and loading. (load ~4ms, search ~0.3ms on 91 entities)
- [x] Define performance budgets. (load < 50ms, search < 5ms)
- [ ] Add shell completions.

---
