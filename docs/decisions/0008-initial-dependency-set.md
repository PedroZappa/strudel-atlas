# ADR-0008: Initial dependency set

- Status: Accepted
- Date: 2026-11-30

## Context

Dependencies require explicit approval. Atlas prefers a small, well-maintained set and must avoid databases, servers, async runtimes and search services in the initial implementation.

## Decision

Approve the following initial dependencies:

- `serde` and `serde_json` for canonical JSON serialization and deserialization.
- `thiserror` for explicit error types.
- `clap` for the CLI when Phase 5 begins.

Do not add `jsonschema`, a fuzzy-search crate, logging or async crates, database crates, or benchmark crates until a concrete need is established and approved.

## Alternatives

- Omit `clap` until Phase 5: marginally smaller Phase 1 dependency graph, but delays CLI design.
- Add a fuzzy-search crate immediately: faster fuzzy implementation, but unnecessary before measurement.
- Add benchmarking infrastructure now: premature before a real dataset exists.

## Rationale

Each approved dependency has a direct requirement. Deferred dependencies lack a verified need and would increase maintenance and supply-chain surface.

## Consequences

- Dependencies are added only when their phase starts.
- Any additional dependency requires a new approval.
- Version selection and feature flags are recorded when dependencies are first added.

## Version selection

- 2026-11-30 — Phase 1: `serde` 1 with the `derive` feature was added as a runtime dependency; `Cargo.lock` resolved `serde` 1.0.229.
- 2026-11-30 — Phase 1: `serde_json` 1 was added as a dev-dependency for shared metadata tests; `Cargo.lock` resolved `serde_json` 1.0.154.
- 2026-11-30 — Phase 1: `serde_json` 1 was promoted to a runtime dependency for domain-specific parameter default values. The resolved version remains 1.0.154.
- `thiserror` and `clap` remain unadded until their implementation phases.

## Later additions (2026-12-21)

- `thiserror` was added for explicit error types (`AtlasError`, `IngestionError`).
- `clap` was added for the `atlas` binary.
- `clap_complete` was added for generated shell completions; the opt-in review wizard that also used it was later removed.

No other runtime dependencies were introduced. The lockfile still resolves `serde` 1.0.229, which the registry now marks as yanked; updating it requires explicit approval.
