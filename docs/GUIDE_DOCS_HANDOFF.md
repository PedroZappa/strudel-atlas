# Handoff: ingest official Strudel website guides

**Status:** implemented 2026-12-26. Phase 0 operator decisions were settled
(pinned official URLs, local path override for `strudel-mcp`, `:StrdlMcpDoc`
float, existing MCP `resources/read`). Verification results are recorded at the
end of this file.

**Goal:** make the official Strudel website docs and guides (prose pages, not
JSDoc API entries) part of the canonical Atlas knowledge dataset so that
`strudel-mcp` and `strdl.nvim` can consume them without duplicating reference
data.

## Context

- This project is the single canonical knowledge source for the ecosystem; see
  `AGENTS.md`, `docs/INTEGRATION_TASKS.md`, `docs/integrations.md` and
  `docs/ingestion.md`.
- `sources/sources.json` already lists official guide sources (workshop,
  recipes, mini-notation, synths, technical manuals). Two explicitly say
  `"page content not yet ingested"`.
- `src/ingestion/live_docs.rs` only parses the JSDoc `live-docs` array. Website
  guide pages are prose/HTML/MDX and need a separate ingestion path, not a hack
  on top of the JSDoc parser.
- Canonical data lives under `data/<domain>/<id>.json`; unreviewed candidates
  live under `candidates/`; `generated/*` are generated artifacts.
- Upstream Strudel and Atlas are AGPL-3.0-or-later. Preserve source URL,
  license and attribution; keep prose bounded; avoid copying large
  documentation blocks wholesale; mark records `documentation_derived`, never
  `source_verified`.

## Implementation tasks

1. Store the pinned source pages under `sources/` (for example one JSON
   snapshot `sources/strudel-guides-current.json`) and register each page in
   `sources/sources.json` with `url`, `retrieved_at`, `license` and
   `attribution`.
2. Add a guide-page ingestion module under `src/ingestion/` and a CLI
   subcommand (for example `atlas ingest-guides <pages.json> --source-id <id>`)
   that extracts bounded plain text, headings, code examples and links, then
   writes candidates into `candidates/concepts/`, `candidates/recipes/` and
   `candidates/examples/` using the canonical ID and entity schema in
   `src/model/` and `schemas/`.
   - Use existing `EntityType` variants: `Concept`, `Technique`, `Recipe`,
     `Tutorial`, `Workflow`, `Example`.
   - Skip duplicates and alias collisions; attach `sources`, `attribution`
     and `relationships` where identifiable.
3. Reuse the existing review flow: `atlas candidates list`,
   `atlas candidates validate`, `atlas candidates promote --apply`. Never
   overwrite canonical data automatically.
4. Regenerate all committed exports with `make generate` and bump
   `dataset_version` in `data/manifest.json` to `0.2.0` (schema stays `1`).
5. Update `src/embedded.rs` tests (they currently assert exactly 652 entities,
   18 sources and version `0.1.0`), `docs/ingestion.md`,
   `docs/integrations.md`, `docs/INTEGRATION_TASKS.md`, `README.md` and
   `CHANGELOG.md`.

## Boundaries

- Offline queries stay offline; no network in the library or normal CLI
  queries.
- Do not duplicate API/JSDoc records already in `data/functions/` and
  `data/methods/`; add cross-references via `relationships` instead.
- Do not change entity schemas unless strictly necessary; no new dependencies
  without explicit approval.
- Follow `AGENTS.md`: explicit errors, no panics for user-facing failures,
  generated artifacts never hand-edited.

## Exit criteria

Report exact commands and results:

- `atlas validate`, `atlas dataset stats`, `atlas candidates validate`
- `make verify` (fmt-check, lint, check, test, doc-check)
- `make generate` produces a clean diff of `generated/*`
- `atlas search <guide term>` and `atlas info <new entity id>` return the new
  guide records with correct `sources` and `attribution`

## Next handoff

After verification, proceed to
[`../../strudel-mcp/docs/development/GUIDE_DOCS_HANDOFF.md`](../../strudel-mcp/docs/development/GUIDE_DOCS_HANDOFF.md).

## Verification (2026-12-26)

- `atlas validate`: 979 entities, 44 sources, 0 errors (3 expected upstream alias warnings).
- `atlas dataset stats`: 979 entities; `candidates/` empty after promotion.
- `atlas candidates validate`: 0 errors on 327 guide candidates before promotion.
- `make verify`: fmt-check, lint, check, 110 tests and strict rustdoc all passed.
- `make generate`: regenerated `generated/*` with a clean deterministic diff.
- `atlas search "mini-notation"` and `atlas info tutorial.learn.mini-notation`
  return the new guide records with per-page `sources` and `attribution`.
