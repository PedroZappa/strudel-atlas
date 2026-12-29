# Changelog

## Unreleased

- Added `generated/live-docs-normalized.json` via
  `atlas export --format live-docs-normalized`, making Atlas the single owner of
  upstream JSDoc HTML-to-plain-text normalization for editor consumers
  (`export::live_docs`), with deterministic prose parity for core functions.
- A-13 mini-notation coverage: added five operator records (`degrade`, `tail`,
  `feet`, `alternation`, `step-marker`) and populated `parser_mappings` for all
  17 `operator.mini.*` records with `tree-sitter-strudel@3.0.2` CST node kinds.
- A-14 upstream verification: all 13 entities absent from the latest live-docs
  extract were verified against `uzu/strudel` main tree `e1928d26` via the
  pinned `upstream.main-e1928d26` source and retained with `source_verified`
  and exact file/line attribution; per-entity decisions are in
  `docs/provenance.md`.
- A-16 alignment: added `function.kabelsalat-s` (`name: S`) with pinned
  `@strudel/core@1.3.0` `Pattern.K` JSDoc provenance (LSP ADR-201).
- Canonical dataset now has 985 entities across 45 sources;
  `dataset_version` remains `0.2.0` (local working-tree changes pending a
  separate release decision).

## 0.2.0 — 2026-12-26

- Added `atlas ingest-guides` and `ingestion::ingest_guides` for pinned official
  `strudel.cc` guide pages (`sources/strudel-guides-current.json`, 26 pages).
- Registered 26 per-page sources in `sources/sources.json`; source catalog now
  has 44 entries.
- Promoted 327 bounded `documentation_derived` guide entities (26 tutorials,
  289 concepts, 12 recipes) with per-page attribution and `related_to` links.
- Canonical dataset now has 979 entities; `dataset_version` is `0.2.0`
  (`schema_version` unchanged at `1`).

## 0.1.0 — 2026-12-22

- Initial crates.io release with embedded dataset, offline CLI and public
  library API; 652 entities, 18 sources, `dataset_version: 0.1.0`.
