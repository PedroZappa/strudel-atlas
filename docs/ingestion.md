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

Resolved decision: implement the ingestion core in Rust; use external scripts only when a concrete source requires it, with per-dependency approval. See [roadmap](roadmap.md#resolved-architecture-decisions).

## Ingestion contract

- Candidate data lives in `candidates/` mirroring `data/`.
- Load via `ingestion::load_candidates`.
- Normalize via `ingestion::normalize_entity`.
- Detect duplicates via `ingestion::detect_duplicates`.
- Review via `atlas candidates list`.
- Promote reviewed candidates into `data/` manually.
- Never overwrite canonical data automatically.

### Implemented first pass

`atlas ingest <live-docs.json> --source-id <id> [--out candidates]` reads a pinned JSDoc JSON array and writes new candidates under `<out>/<domain>/<id>.json`. Relative paths resolve under `--root`. The pinned input is `official.live-docs`: the 616-entry Strudel 1.2.5 extract fetched 2026-12-13 from the public REPL bundle, recorded in `sources/sources.json` with its AGPL-3.0-or-later license and attribution.

Upstream prose and code examples are **not** copied. Descriptions are Atlas-authored from structured fields; aliases, parameter names/types, defaults and return types are factual JSDoc metadata. Generated records are `documentation_derived`, not automatically `source_verified`.

Ingestion skips entities already present by canonical ID or alias, unsupported packages/tags/names, and candidate files that already exist. It never writes to `data/`. The first pass produced 514 candidates (357 methods, 157 functions): 21 skipped as existing, 81 unsupported, 0 rejected. Candidates remain unreviewed until promoted manually after validation.
