# Implementation roadmap

Short index of active and blocked work. The authoritative specification is [`../AGENTS.md`](../AGENTS.md); topic documents are indexed in [`README.md`](README.md). Completed phase detail lives in [`roadmap-archive.md`](roadmap-archive.md).

## Status rules

- `- [ ]` means the item has not been verified as complete.
- `- [x]` means the item is complete with evidence in a commit, test output or linked document.
- Check an item only after its exit criteria are met; update this file in the same change.
- Deferred work carries a reason and a revisit trigger.
- Completed phases are archived and reduced here to one index line.

## Current position

Phases 0–10 and 12–16 are complete; see the [archive](roadmap-archive.md). Phase 11 (external integrations) was intentionally deferred: integrations are owned by consumer projects, not Atlas core.

The canonical dataset has 652 entities across 11 domains from 18 recorded sources; entity records are `documentation_derived`, while pinned package records for `superdough` and `pattern` are `source_verified`. The 514 candidates from the pinned JSDoc extract were promoted with `atlas candidates promote --apply` after validation, and 501 records were later refreshed with bounded upstream prose and examples carrying per-entity attribution. `candidates/` is now empty. The crate can be consumed offline through the library, the CLI and deterministic generated exports, including an in-memory constructor for embedded datasets. `make verify` passes (formatting, Clippy, type-check and 81 tests). `atlas validate` runs full dataset checks with zero errors, and `cargo package --allow-dirty --offline` verifies the crate for publication.

## Active work

No active implementation item. The next decisions and deferred items are listed below.

## Blocked / awaiting owner

- [ ] Release choice for external consumers: publish Atlas or vendor it (MCP D-03).

## Deferred work

- **Version-aware queries.** Version strings are stored but not queryable. Reason: no consumer requires version-specific answers yet. Trigger: a concrete version-compatibility query from an integration.
- **Packaged dataset loading.** `Atlas::from_json` covers embedded datasets; bundling a dataset inside the crate remains deferred. Reason: consumers can embed `generated/dataset.json` themselves. Trigger: a distribution requirement that needs a self-contained crate.
- **Embeddings, vector search and external search services.** Reason: deterministic local search is sufficient. Trigger: measured failure of deterministic search on a larger dataset.
- **Database backends.** Reason: the canonical store is file-based. Trigger: a scale or concurrency requirement files cannot satisfy.
- **MCP or local-service dependency in the core.** Reason: integrations stay outside Atlas. Trigger: none; this would require an explicit specification change.
- **Shell completion installation.** Generation is implemented; deployment remains downstream. Trigger: a packaging request.

## Known limitations

Thirteen promoted entities were absent from the latest upstream docs and were deliberately left untouched:

`function.applygraduallowpass`, `function.euclidrot`, `function.exportcheckpoint`, `function.getallchanneldata`, `function.keydown`, `function.olaprocessor`, `function.randomsample`, `method.choose`, `method.cpm`, `method.fadetime`, `method.octave`, `method.panspan`, `method.pansplay`.

`cargo package --allow-dirty --offline` succeeds, but the lockfile contains yanked `serde 1.0.229` entries; updating them needs explicit approval.

## Completed

| Phase | Closed | Record |
| --- | --- | --- |
| 0–10 | 2026-11-30 → 2026-12-21 | [roadmap-archive.md](roadmap-archive.md) |
| 12–15 | 2026-12-21 | [roadmap-archive.md](roadmap-archive.md) |
| 16 — consumer readiness | 2026-12-21 | [roadmap-archive.md](roadmap-archive.md) |
| A-01 — forward-compatible loading | 2026-12-21 | model fixtures and mixed-dataset loading tests; [data-model.md](data-model.md) |
| A-02 — pinned-source ingestion | 2026-12-21 | `tests/ingestion.rs`, 514 generated candidates; [ingestion.md](ingestion.md) |
| A-03 — candidate promotion | 2026-12-21 | 514 candidates validated and promoted |
| A-04 — latest docs refresh | 2026-12-21 | 45 new entities and 501 field updates; 652-entity dataset |
| A-05 — credited upstream prose | 2026-12-21 | 501 records with bounded prose/examples and `attribution`; [provenance.md](provenance.md) |
| A-06 — validation and release prep | 2026-12-21 | `search --type`, full `validate` ([validation.md](validation.md)), content change detection ([maintenance.md](maintenance.md)); crates.io metadata and package dry run |
