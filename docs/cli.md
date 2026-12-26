# CLI

## Purpose

The CLI provides an independent interface to Atlas and serves as the first practical consumer of the library.

It must be useful for:

- Quick reference lookup.
- Search.
- Mini-Notation inspection.
- Package exploration.
- Relationship discovery.
- Dataset validation.
- Dataset maintenance.
- Export.

## Command structure

The CLI should support the following command families.

### Search

    atlas search <query>

Options should eventually include:

    --type
    --category
    --package
    --tag
    --version
    --limit
    --format

### Entity information

    atlas info <entity>
    atlas info function.jux
    atlas info jux

### Mini-Notation

    atlas mini <symbol-or-name>
    atlas mini '*'
    atlas mini '[]'
    atlas mini '(3,8)'

### Package

    atlas package <name>
    atlas package core
    atlas package mini

### Related entities

    atlas related <entity>

### Examples

    atlas examples <query>
    atlas examples polymeter

### Validation

    atlas validate
    atlas validate --entity <id>
    atlas validate --schema

### Export

    atlas export --format json
    atlas export --format markdown
    atlas export --format compact-json

### Dataset information

    atlas dataset info
    atlas dataset stats

This is the intended command surface, not a requirement to implement every option in the first phase.

## CLI output

Support:

- Human-readable terminal output.
- JSON output.
- Compact output suitable for scripts.
- Clear error messages.
- Stable exit codes.

Output must be usable in terminal workflows and automation.

## Shell integration

Do not implement shell completion for every shell immediately.

Design the command structure so shell completion can be added later without restructuring the CLI.

## Implemented data root behavior

`atlas --root <PATH>` defaults to `.`. When `<PATH>` contains `data/` and `sources/`, commands load the directory-backed canonical dataset. When it does not, the CLI falls back to the embedded dataset, source catalog and manifest (built with the default `embedded-data` feature), so read-only commands such as `search`, `info`, `mini`, `package`, `related`, `examples`, `export`, `dataset info|stats` and `completions` work offline from any directory. `dataset info` reports `root: embedded` in that mode.

Maintenance commands that need canonical files on disk (`validate`, `candidates`, `ingest`, `ingest-guides`) reject the embedded fallback with a clear error asking for `--root <PATH>`.

`atlas ingest-guides <pages.json> --source-id official.guide [--out candidates] [--overwrite]` ingests pinned official website guide pages from a local JSON snapshot into candidate files. Each page requires a source catalog entry `<source-id>.<url-path>`. See [ingestion.md](ingestion.md#official-website-guide-pages).
