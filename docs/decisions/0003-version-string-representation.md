# ADR-0003: Version string representation

- Status: Accepted
- Date: 2026-11-30

## Context

Strudel packages may not share one versioning scheme, and version information may be unknown. The schema must not force fabricated or normalized values.

## Decision

Represent version values as opaque strings. Use optional semver parsing only when a comparison query needs ordering. Do not require strict semver in the canonical schema.

## Alternatives

- Strict semver everywhere: predictable comparison, but rejects irregular upstream values.
- Opaque strings with no comparison: safest storage, but prevents version-aware range queries.

## Rationale

Opaque strings preserve upstream truth and allow unknown values. Optional parsing supports useful comparisons without making semver a data contract.

## Consequences

- Comparisons must define fallback behavior for non-semver strings.
- Documentation must state when a comparison is approximate or unsupported.
- Version values must never be inferred from first appearance in scraped documentation.
