# Changelog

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
