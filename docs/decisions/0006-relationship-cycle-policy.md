# ADR-0006: Relationship cycle policy

- Status: Accepted
- Date: 2026-11-30

## Context

Relationships are typed and validated. Some knowledge relationships are naturally cyclic, while identity, hierarchy and replacement chains should not be cyclic.

## Decision

Allow cycles only for `RelatedTo`, `Uses` and `Requires`. Prohibit cycles for `AliasOf`, `BelongsToPackage`, `Extends`, `ImplementsConcept`, `SyntaxFor`, `ParsedAs`, `ExampleOf`, `IntroducedInVersion`, `RemovedInVersion`, `ReplacementFor` and `DeprecatedInFavorOf`.

## Alternatives

- Allow cycles everywhere: simple validator, but permits contradictory identity and replacement chains.
- Prohibit all cycles: strict, but rejects valid mutual relevance and dependency knowledge.
- Prohibit only replacement cycles: permissive, but allows invalid identity and hierarchy cycles.

## Rationale

Mutual relevance and dependency are legitimate; identity, ownership, hierarchy and order relations must remain stable and resolvable.

## Consequences

- The validator needs per-relation-type cycle checks.
- Adding a new relation type requires assigning it a cycle policy.
- Detected cycles must be reported with severity appropriate to the relation type.
