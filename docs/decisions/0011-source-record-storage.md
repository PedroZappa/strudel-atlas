# 0011 — Source record storage

- Status: Accepted
- Date: 2026-12-01

## Context

Canonical entity records need provenance, but source metadata such as publisher, license, upstream version and retrieval details is shared by many entities. The initial model used a minimal `SourceRef` carrying `source_id`, `source_type` and `url`. Phase 1 must define whether full source metadata should be inlined in each entity or stored once in a catalog.

## Decision

Store full source metadata in a shared source catalog and reference it from entities.

- `SourceRecord` contains `source_id`, `name`, `url`, `source_type`, `publisher_or_project`, `upstream_package`, `upstream_version`, `retrieval`, `license`, `attribution` and `schema_version`.
- `EntityCommon.sources` is a list of `SourceRef` values containing only a validated `source_id`.
- `SourceRef` rejects unknown fields so stale inline metadata cannot be silently ignored.
- `SourceId` uses the same lowercase dot-separated syntax as canonical entity IDs.
- Verification statuses remain a strict `VerificationStatus` enum with documented meanings.

## Alternatives

1. **Inline full source records in every entity.** Self-contained, but duplicates publisher, license and retrieval metadata and makes updates error-prone.
2. **Hybrid inline records plus catalog.** Flexible, but creates two sources of truth unless the catalog is generated.
3. **Minimal source references only, without a full catalog.** Small entities, but provenance details would be lost or inconsistently recorded.

## Rationale

A shared catalog matches the planned `sources/sources.json` and avoids duplicated metadata. Lightweight references keep entity files small and diffable while preserving stable provenance. Strict source IDs make references safely resolvable by the dataset loader.

## Consequences

- Entity files are not self-contained; loaders must resolve `source_id` values against the catalog.
- Adding a source requires updating `sources/sources.json` before or alongside entities that reference it.
- Source metadata can be reviewed and updated independently of entity records.
- Dataset validation must detect unknown, duplicate and unresolved source IDs.
- `SourceRef` must be updated if entity-specific locators are later required.
