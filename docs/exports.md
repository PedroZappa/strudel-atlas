# Data exports

## Purpose

Atlas must provide knowledge exports for consumers that do not use the Rust library.

## Required formats

Initially:

- Full JSON dataset.
- Entity-specific JSON.
- Compact JSON.
- Generated Markdown reference.

## Export requirements

- Deterministic output.
- Stable ordering.
- Valid encoding.
- Schema/version metadata.
- No accidental internal data leakage.
- Preserve entity IDs.
- Preserve relevant provenance.
- Support selective export where practical.

## Generated artifacts

Generated files must be reproducible.

Do not manually modify generated artifacts.

The project must clearly distinguish canonical data from generated output.

## Implemented artifacts

`make generate` rebuilds the committed exports from `data/` and `sources/`: `dataset.json`, `dataset.compact.json`, `reference.md`, `dataset.meta.json` and `sources.json`. The entity exports stay plain arrays in canonical ID order; `dataset.meta.json` carries the dataset version, schema version, entity and source counts, and artifact paths; `sources.json` carries the full source catalog with URLs, licenses and attribution. This keeps the export shape stable for consumers while providing the metadata and provenance required above. Generated files are reproducible and must not be edited by hand. `reference.md` includes each entity's canonical ID, snake_case entity type and sanitized description; the CLI delegates all export formats to `strudel_atlas::export`, so library and CLI output cannot diverge.
