# Relationship model

## Requirements

Relationships must be explicit, typed and validated.

The system must support:

- Related entity.
- Alias of.
- Belongs to package.
- Uses entity.
- Requires entity.
- Extends entity.
- Implements concept.
- Syntax for.
- Parsed as.
- Example of.
- Replacement for.
- Deprecated in favor of.
- Introduced in version.
- Removed in version.

Only introduce relationship types when their meaning is clear and useful.

## Relationship integrity

Validation must detect:

- Missing targets.
- Invalid IDs.
- Duplicate relationships.
- Invalid relationship types.
- Unintended cycles in relationships where cycles are prohibited.
- Self-references where inappropriate.
- Contradictory replacement relationships.

Do not prohibit cycles indiscriminately. Some knowledge relationships are naturally cyclic.

Resolved decision: allow cycles only for `RelatedTo`, `Uses`, and `Requires`; prohibit cycles for identity, hierarchy and order relations. See [roadmap](roadmap.md#resolved-architecture-decisions).

## Relationship retrieval

The query API must support retrieving related entities.

Consumers should be able to ask:

- What is related to this function?
- What operators belong to this category?
- What functions implement this concept?
- What package owns this function?
- What examples use this function?
- What concepts relate to this operator?
- What alternatives exist?
