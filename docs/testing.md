# Testing strategy

## Unit tests

Test:

- Entity models.
- ID handling.
- Serialization.
- Deserialization.
- Alias resolution.
- Query filters.
- Search ranking.
- Relationships.
- Version logic.
- Validation rules.

## Dataset tests

Test the complete canonical dataset:

- Schema compliance.
- Unique IDs.
- Relationship integrity.
- Duplicate detection.
- Alias conflicts.
- Source integrity.
- Version consistency.

## Integration tests

Test:

- Dataset loading.
- Query operations.
- Search.
- CLI operations.
- Export.
- Consumer integration boundaries.

## Regression tests

Add tests for discovered bugs.

Do not remove regression tests without a documented reason.

## Performance tests

Benchmark:

- Dataset loading.
- Exact lookup.
- Alias lookup.
- Prefix search.
- Fuzzy search.
- Filtered search.
- Relationship lookup.
- Export.

Use realistic datasets.

Do not invent performance targets before establishing baseline measurements.

After baselines exist, define measurable performance budgets.

## Test reporting

Never claim tests pass without running them.

Report:

- Tests executed.
- Tests passed.
- Tests failed.
- Tests skipped.
- Limitations.
- Performance measurements, when applicable.
