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

The canonical dataset has 979 entities across 11 domains from 44 recorded sources; API and guide records are `documentation_derived`, while pinned package records for `superdough` and `pattern` are `source_verified`. The 514 candidates from the pinned JSDoc extract were promoted with `atlas candidates promote --apply` after validation, and 501 records were later refreshed with bounded upstream prose and examples carrying per-entity attribution. The 327 guide records from 26 pinned official website pages were then ingested with `atlas ingest-guides` and promoted through the same validated flow. `candidates/` is now empty. The crate can be consumed offline through the library, the CLI and deterministic generated exports, including an in-memory constructor for embedded datasets. `make verify` passes (formatting, Clippy including `missing_docs` and `missing_errors_doc`, type-check, tests and strict rustdoc), and `atlas validate` reports zero errors with three expected upstream alias warnings.

Phase 0 decisions for the cross-project guide-docs plan in [`../../PLAN_GUIDE_DOCS.md`](../../PLAN_GUIDE_DOCS.md) were settled on 2026-12-26: pinned official `strudel.cc` URLs, a local path override for `strudel-mcp`, the `:StrdlMcpDoc` float in `strdl.nvim`, and existing MCP `resources/read`. Atlas Phase 1 ([`GUIDE_DOCS_HANDOFF.md`](GUIDE_DOCS_HANDOFF.md)) is complete with `dataset_version: 0.2.0`. Phases 2 (`strudel-mcp`) and 3 (`strdl.nvim`) are owned by those consumer projects.

## Active work

No active implementation item in Atlas. The remaining guide-docs phases belong to `strudel-mcp` and `strdl.nvim`.

## Blocked / awaiting owner

None.

## Deferred work

- **Publishing `0.2.0` to crates.io.** Reason: owner chose a local path/`[patch]` override for `strudel-mcp` development. Trigger: a request to release the guide dataset through crates.io and bump the `strudel-mcp` pin.
- **Phase 11 — external integrations.** Reason: integrations are owned by consumer projects, not Atlas core; see [`INTEGRATION_TASKS.md`](INTEGRATION_TASKS.md) and [`integrations.md`](integrations.md). Trigger: a core-level integration requirement in a revised specification.
- **Version-aware queries.** Version strings are stored but not queryable. Reason: no consumer requires version-specific answers yet. Trigger: a concrete version-compatibility query from an integration.
- **Embeddings, vector search and external search services.** Reason: deterministic local search is sufficient. Trigger: measured failure of deterministic search on a larger dataset.
- **Database backends.** Reason: the canonical store is file-based. Trigger: a scale or concurrency requirement files cannot satisfy.
- **MCP or local-service dependency in the core.** Reason: the guide-docs plan keeps MCP access in `strudel-mcp` (`resources/read`) and the Neovim client, outside Atlas. Trigger: none; this would require an explicit specification change.
- **Shell completion installation.** Generation is implemented; deployment remains downstream. Trigger: a packaging request.

## Known limitations

Thirteen promoted entities were absent from the latest upstream docs and were deliberately left untouched; rationale and source details are in [provenance.md](provenance.md#entities-absent-from-the-latest-documentation-extract):

`function.applygraduallowpass`, `function.euclidrot`, `function.exportcheckpoint`, `function.getallchanneldata`, `function.keydown`, `function.olaprocessor`, `function.randomsample`, `method.choose`, `method.cpm`, `method.fadetime`, `method.octave`, `method.panspan`, `method.pansplay`.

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
| R-01 — crates.io 0.1.0 release | 2026-12-22 | Published `strudel-atlas 0.1.0` with default `embedded-data` and CLI fallback; [ADR-0012](decisions/0012-crates-io-publication.md) |
| A-07 — official website guide ingestion | 2026-12-26 | 26 pinned pages, 327 candidates promoted; 979 entities, 44 sources, `dataset_version: 0.2.0`; [GUIDE_DOCS_HANDOFF.md](GUIDE_DOCS_HANDOFF.md), [ingestion.md](ingestion.md#official-website-guide-pages) |
| A-08 — guide extraction and promotion hardening | 2026-12-26 | nesting-aware HTML extraction, no truncated code or injected scripts, malformed/symlinked candidate rejection, `--out` confinement, `serde_json` 1.0.157; `make verify`, `atlas validate` |
| A-09 — release integrity gates | 2026-12-26 | CWD-independent validation, normalized guide cross-links and duplicate-ID errors, embedded/generated content equivalence, export freshness, `ingest-guides` CLI tests, CI `--locked` and `--no-default-features`; 103 tests |
| A-10 — hardening | 2026-12-26 | shared control-character/ANSI sanitization, snapshot license drift detection, `fetch_url` confinement, atomic canonical writes, exhaustive domain mapping, snake_case CLI exports, explicit serialization errors; 110 tests |
| A-11 — CI supply-chain hardening | 2026-12-26 | SHA-pinned checkout, toolchain and RustSec audit-install actions; `cargo audit --deny warnings` job; `contents: read` permissions |
