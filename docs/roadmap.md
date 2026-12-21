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

The dataset has 91 entities across 11 domains from 14 recorded sources, all marked `documentation_derived`. The crate can be consumed offline through the library, the `atlas` CLI and deterministic generated exports, including an in-memory constructor for embedded datasets. With the current changes, `make verify` passes (formatting, Clippy, type-check and 69 tests).

## Active work

### A-02 — Bulk ingestion from pinned sources

- [ ] Status: Proposed (P1).
- Outcome: reviewed candidate pipeline from pinned `@strudel/reference@1.2.2` and the 616-entry JSDoc extract, with honest verification status.
- Blocked on: owner decision on redistributing upstream prose and examples.

## Blocked / awaiting owner

- [ ] Release choice for external consumers: publish Atlas or vendor it (MCP D-03).
- [ ] Legal review for redistribution of bulk upstream text.

## Deferred work

- **Version-aware queries.** Version strings are stored but not queryable. Reason: no consumer requires version-specific answers yet. Trigger: a concrete version-compatibility query from an integration.
- **Packaged dataset loading.** `Atlas::from_json` covers embedded datasets; bundling a dataset inside the crate remains deferred. Reason: consumers can embed `generated/dataset.json` themselves. Trigger: a distribution requirement that needs a self-contained crate.
- **CLI polish.** `search --type` is parsed but ignored, `validate` is load-based only, and change detection compares IDs without content hashes. Reason: library APIs cover these needs. Trigger: explicit CLI consumer demand.
- **Embeddings, vector search and external search services.** Reason: deterministic local search is sufficient. Trigger: measured failure of deterministic search on a larger dataset.
- **Database backends.** Reason: the canonical store is file-based. Trigger: a scale or concurrency requirement files cannot satisfy.
- **MCP or local-service dependency in the core.** Reason: integrations stay outside Atlas. Trigger: none; this would require an explicit specification change.
- **Shell completion installation.** Generation is implemented; deployment remains downstream. Trigger: a packaging request.

## Completed

| Phase | Closed | Record |
| --- | --- | --- |
| 0–10 | 2026-11-30 → 2026-12-21 | [roadmap-archive.md](roadmap-archive.md) |
| 12–15 | 2026-12-21 | [roadmap-archive.md](roadmap-archive.md) |
| 16 — consumer readiness | 2026-12-21 | [roadmap-archive.md](roadmap-archive.md) |
| A-01 — forward-compatible loading | 2026-12-21 | model fixtures and mixed-dataset loading tests; [data-model.md](data-model.md) |
