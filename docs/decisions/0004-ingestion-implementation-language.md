# ADR-0004: Ingestion implementation language

- Status: Accepted
- Date: 2026-11-30

## Context

Ingestion retrieves untrusted external content and transforms it into candidate canonical records. The specification requires validation, provenance and review before publication. Some retrieval sources may be easier to access with scripting languages.

## Decision

Implement the ingestion core in Rust: normalization, entity identification, duplicate detection, provenance attachment, validation and review support. Use external scripts only when a concrete source requires them, and approve any script dependency separately.

## Alternatives

- All ingestion in Rust: maximum consistency, but awkward for unusual source formats.
- Python or Node ingestion with Rust validation only: flexible retrieval, but a larger runtime surface and split ownership.

## Rationale

Keeping the canonical pipeline in Rust prevents validation bypass and maintains one language for data contracts. Scripts remain possible without becoming the default architecture.

## Consequences

- The ingestion module owns candidate data and review state transitions.
- Scripts are exceptions and must be documented with their source and dependencies.
- Ingested content is never executed as knowledge data.
