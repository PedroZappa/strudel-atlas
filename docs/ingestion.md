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
