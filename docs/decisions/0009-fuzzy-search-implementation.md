# ADR-0009: Fuzzy search implementation

- Status: Accepted
- Date: 2026-11-30

## Context

Atlas requires typo tolerance as part of deterministic local search. The initial implementation has no dataset benchmarks yet, and the dependency policy discourages unnecessary crates.

## Decision

Implement a small deterministic Levenshtein-based matcher in Atlas. Do not add a fuzzy-search crate initially. Revisit only if measurements on the real dataset show the implementation is insufficient.

## Alternatives

- Use a maintained fuzzy-search crate: less code to maintain, but an additional dependency.
- Defer fuzzy search until later phases: simpler initial search, but does not satisfy the approved search scope.

## Rationale

A small in-repo edit-distance implementation is sufficient for the expected dataset size, keeps ranking deterministic and avoids a dependency before evidence demands one.

## Consequences

- The matcher must be unit tested for distance, ties and deterministic ordering.
- Performance must be measured with the real dataset.
- Replacing it with a crate requires a new ADR and dependency approval.
