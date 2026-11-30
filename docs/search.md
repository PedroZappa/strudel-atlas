# Search and query engine

## Core requirements

Implement a reusable search and query engine in Rust.

It must be usable from the library, CLI and future integrations.

## Search operations

### Exact lookup

Find an entity by canonical ID or exact name.

### Alias lookup

Resolve an alias to its canonical entity.

### Prefix search

Search names and identifiers using prefixes.

### Fuzzy search

Support approximate spelling and typo tolerance.

Resolved decision: implement a deterministic Levenshtein-based matcher in Atlas; add no fuzzy-search crate unless real-dataset measurements justify one. See [ADR-0009](decisions/0009-fuzzy-search-implementation.md).

### Filtered search

Filter by:

- Entity type.
- Domain.
- Category.
- Package.
- Tags.
- Verification status.
- Version compatibility.

### Relationship search

Retrieve related entities based on typed relationships.

### Symbol search

Search Mini-Notation and other symbolic constructs.

Symbol search must handle special characters without treating them as ordinary punctuation that gets discarded.

### Example search

Search code examples and recipes where appropriate.

Example searching may be implemented separately from entity search if doing so improves clarity or ranking.

## Search ranking

Search ranking should prioritize:

1. Exact canonical ID.
2. Exact name.
3. Exact alias.
4. Prefix match.
5. Strong fuzzy match.
6. Category or package match.
7. Description match.
8. Example match.
9. Relationship-derived match.

The ranking must be deterministic.

## Search result model

Search results must include sufficient metadata:

- Entity ID.
- Canonical name.
- Entity type.
- Description or summary.
- Match type.
- Match score, if relevant.
- Relevant category.
- Package.
- Verification status.

Do not expose arbitrary internal ranking implementation details as a stable public contract.

## Search performance

Search should be fast for the expected size of a comprehensive Strudel reference dataset.

Do not prematurely optimize.

Benchmark the real dataset before introducing complex indexing.
