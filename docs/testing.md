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

## Performance baseline (advisory)

`examples/benchmark.rs` provides an opt-in, dependency-free measurement harness
over the committed 985-entity dataset. `make bench` writes
`benchmarks/baseline.json`; `make bench-check` re-measures and prints p50/p95/p99
deltas without a pass/fail gate. Neither command is part of `make verify`.

Each workload runs 5 untimed warmups then 30 timed iterations (10 for the
compact export), reporting nearest-rank percentiles (`ceil(q × n) - 1`) in
milliseconds alongside mean, min and max. Environment metadata records OS,
architecture, CPU model, logical CPUs, total memory, `rustc --version`, crate
version, dataset entity count and Linux peak RSS (`VmHWM`). On the recorded
linux x64 / i9-12900KF / `rustc 1.100.1` host, `dataset_load` was ~11.3 ms p50,
`compact_export` ~0.78 ms p50, `fuzzy_search` ~0.27 ms p50, `prefix_search`
~0.26 ms p50, `filtered_search` ~0.08 ms p50, and exact/alias/relationship
lookups below timer resolution. Peak RSS was ~8.6 MiB.

These are measured observations, not approved budgets. Any numeric threshold
must be proposed against this baseline and explicitly approved before entering
a blocking gate. Search match priority is covered by deterministic regression
tests in `tests/search.rs` and bounded edit-distance unit tests in
`src/search/mod.rs`.
