# Source ingestion

## Purpose

The ingestion system is responsible for retrieving external information and transforming it into candidate canonical knowledge.

It must not be allowed to bypass validation or directly corrupt canonical datasets.

## Ingestion stages

Implement a pipeline containing:

1. Source discovery.
2. Retrieval.
3. Extraction.
4. Normalization.
5. Entity identification.
6. Duplicate detection.
7. Provenance attachment.
8. Validation.
9. Review or acceptance.
10. Dataset publication.

## Initial source priorities

Prioritize:

1. Official Strudel reference.
2. Official Strudel source repository.
3. Official package manifests and metadata.
4. Official tutorials.
5. Official workshops and educational material.
6. Official technical manuals.
7. Other sources when necessary to cover gaps.

Community sources must be clearly identified as such.

## Ingestion safety

- Do not execute ingested content.
- Treat external content as untrusted.
- Do not blindly import arbitrary JSON.
- Validate extracted records.
- Preserve provenance.
- Detect malformed content.
- Detect conflicting identifiers.
- Detect duplicates.
- Report unsupported structures.
- Do not silently discard information.

## Initial ingestion scope

The initial ingestion implementation should focus on a manageable, verifiable set:

- Official package catalog.
- Core API reference.
- Mini-Notation reference.
- Function and method definitions.
- Parameters.
- Aliases.
- Examples.
- Source metadata.

Other domains should be progressively added.

## Manual review support

The ingestion system must support candidate data and review workflows.

It should be possible to distinguish:

- New candidate entities.
- Existing records needing updates.
- Conflicting records.
- Unverified records.
- Records accepted into the canonical dataset.

Do not build an elaborate web-based review interface in the initial phases.

A CLI-based inspection and review workflow is sufficient initially.

Resolved decision: implement the ingestion core in Rust; use external scripts only when a concrete source requires it, with per-dependency approval. See [ADR-0004](decisions/0004-ingestion-implementation-language.md).

## Ingestion contract

- Candidate data lives in `candidates/` mirroring `data/`.
- Load via `ingestion::load_candidates`.
- Normalize via `ingestion::normalize_entity`.
- Detect duplicates via `ingestion::detect_duplicates`.
- Review via `atlas candidates list`.
- Promote reviewed candidates into `data/` manually.
- Never overwrite canonical data automatically.

### Implemented first pass

`atlas ingest <live-docs.json> --source-id <id> [--out candidates] [--overwrite]` reads a pinned JSDoc JSON array and writes new candidates under `<out>/<domain>/<id>.json`. Relative paths resolve under `--root`. Existing candidate files are skipped unless `--overwrite` is set; canonical data is never written. The pinned input is `official.live-docs`: the 616-entry Strudel 1.2.5 extract fetched 2026-12-13 from the public REPL bundle, recorded in `sources/sources.json` with its AGPL-3.0-or-later license and attribution.

Upstream prose and code examples **are** copied, bounded and converted from HTML to plain text. Each record that carries them has an `attribution` field naming the source, URL and AGPL-3.0-or-later license. Aliases, package ownership, parameter names/types, defaults and return types are factual JSDoc metadata. Candidates with a package present in the catalog get a `belongs_to_package` relationship. Aliases already used by canonical data or by an earlier candidate are dropped, preventing collisions. Generated records are `documentation_derived`, not automatically `source_verified`.

Ingestion skips entities already present by canonical ID or alias and unsupported packages/tags/names. The first pass produced 514 candidates (357 methods, 157 functions): 21 skipped as existing, 81 unsupported, 0 rejected. `atlas candidates validate` checks duplicate IDs, alias collisions, unknown sources and packages, and unresolved relationship targets.

`atlas candidates promote` is a dry run by default and reports how many records would be written. With `--apply`, it refuses to promote if validation reports any error, overwrites an existing canonical file only when the candidate content differs from the loaded canonical entity, and removes the promoted candidate files so no duplicate knowledge remains. All 514 candidates were validated and promoted. The 255 promoted `superdough` records were assigned a pinned package entity (`package.superdough`, npm 1.4.0) with `belongs_to_package` relationships.

### Latest-docs field refresh

`atlas ingest sources/strudel-docs-current.json --source-id official.live-docs-current --refresh` reads the pinned 624-entry extract from the current public REPL page. `--refresh` produces two kinds of candidates: new entities for IDs absent from the dataset, and field updates for existing `official.live-docs` entities. Updates keep the stable ID and constraints, and rebuild descriptions, examples, parameter descriptions, aliases, tags/categories, parameters, returns, signatures and package ownership from the newer source, with attribution recorded on the entity. Both source IDs are retained on updated records.

The first refresh produced 45 new entities and 501 updates. Thirteen entities absent from the current docs were left untouched. Promotion uses the same validated dry-run and `--apply` flow, with the additional rule that an existing record is overwritten only when the candidate carries a source the canonical record does not have.

### Official website guide pages

`atlas ingest-guides sources/strudel-guides-current.json --source-id official.guide [--out candidates] [--overwrite]` reads a pinned snapshot of official `strudel.cc` prose pages and writes candidates without touching `data/`. The snapshot records `retrieved_at`, `license`, `attribution` and one `{ url, title, html }` entry per page. The initial pinned snapshot contains 26 pages across `workshop/`, `learn/`, `recipes/` and `technical-manual/`, fetched 2026-12-26 and registered individually in `sources/sources.json` as `official.guide.<url-path>` (for example `official.guide.learn.mini-notation`).

Extraction reads the `<article class="content">` prose container with a nesting-aware tag scanner that ignores comments, scripts, styles, SVGs, navigation and inline REPL metadata, including nested elements. It collects bounded plain text (max 6000 characters per entity), headings, up to four code examples per entity (max 600 characters each) and internal `strudel.cc` links. Code blocks exceeding the bound are omitted rather than truncated so published examples remain syntactically valid. Empty or boilerplate JSDoc sub-headings (`Arguments`, `Returns`, `Examples`, `Syntax` and similar) are skipped so guide entities do not duplicate API/JSDoc records; cross-references use `related_to` relationships instead.

Each page produces one `tutorial.<url-path>` entity with its bounded prose and examples. Substantive `h2`/`h3` sections produce `concept.<url-path>.<heading>` entities; sections of `/recipes/recipes/` with code produce `recipe.recipes.recipes.<heading>` records with `complexity: beginner`. Every candidate is `documentation_derived`, has `version: null`, carries its per-page `source_id` and an `attribution` string naming the page URL, `AGPL-3.0-or-later` and the Strudel contributors. Page and section entities link to each other via `related_to`, and internal links to other pinned pages become `related_to` relationships.

All 327 candidates passed `atlas candidates validate` (0 errors) and were promoted with `atlas candidates promote --apply`. The canonical dataset now contains 979 entities and 44 sources; `candidates/` is empty. Re-running ingestion requires a matching catalog entry for every page in the snapshot and reports an explicit error when one is missing.

Candidate loading rejects unparseable JSON files, symlinks and excessive directory nesting instead of silently discarding them; `atlas candidates promote --apply` deletes only the candidate files it successfully promoted, leaving skipped or invalid files for review. Candidate output directories must lie outside `data/`.
