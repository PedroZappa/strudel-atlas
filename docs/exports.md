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
