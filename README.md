# Strudel Atlas

Structured, searchable reference knowledge for the [Strudel](https://strudel.cc/) ecosystem.

Atlas is one canonical knowledge source consumed by many tools: a Rust library, a standalone CLI, and language-independent JSON exports. It holds entity descriptions, parameters, aliases, relationships, provenance, verification status and version metadata. It does **not** execute Strudel code, parse source files, or implement editor UI. Queries work entirely offline.

The authoritative specification is [AGENTS.md](AGENTS.md); the topic split lives in [docs/](docs/README.md).

## Status

Active early development. The package is at `0.2.1`, the dataset manifest declares `dataset_version: 0.2.1` and `schema_version: 1`, and the canonical dataset contains 985 entities across 11 domains from 45 recorded sources, including 26 pinned official website guide pages. Planned capabilities are tracked in [docs/roadmap.md](docs/roadmap.md); finished phases are archived in [docs/roadmap-archive.md](docs/roadmap-archive.md).

## Requirements

- Stable Rust and Cargo (edition 2024).
- No network access is needed for queries; normal builds fetch dependencies from crates.io once.

## Quick start

Build the library and CLI:

```sh
cargo build
```

Run CLI queries from the repository root:

```sh
cargo run -- search jux
cargo run -- info function.jux          # canonical ID or alias also works
cargo run -- mini '*'                   # Mini-Notation symbol lookup
cargo run -- package core
cargo run -- related function.jux
cargo run -- examples polymeter
cargo run -- dataset info
cargo run -- validate
cargo run -- export --format json
cargo run -- export --format meta       # version and counts for the generated artifacts
cargo run -- export --format sources    # source catalog with licenses and attribution
cargo run -- ingest /path/to/live-docs.json --out candidates
cargo run -- ingest-guides sources/strudel-guides-current.json --source-id official.guide
```

The binary is named `atlas`. Two global options can be set before the subcommand:
`--root <PATH>` (defaults to `.`) and `--format human|json|compact`. For example:

```sh
cargo run -- --format json search fast --limit 5
```

`search` also accepts `--type`, `--category`, `--package`, `--tag` and `--limit`. Shell completion scripts are generated with `atlas completions <shell>` (see `atlas completions --help` for supported shells).

CLI command families: `search`, `info`, `mini`, `package`, `related`, `examples`, `validate`, `export`, `dataset info|stats`, `candidates list|validate|promote`, `ingest`, `ingest-guides`, and `completions`. See [docs/cli.md](docs/cli.md) for the intended command surface.

## Using the library

The `embedded-data` feature is enabled by default, so a crates.io dependency
compiles the dataset, source catalog and manifest into your binary without
needing a path into this checkout:

```toml
[dependencies]
strudel-atlas = "0.2"
```

```rust
use strudel_atlas::{SearchFilters, embedded};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let atlas = embedded::open()?;

    let entity = atlas.get("function.jux").expect("known entity");
    println!("{}: {}", entity.id(), entity.common().name);

    for result in atlas.search("jux", &SearchFilters::default(), 20) {
        println!("{} ({:?})", result.entity_id, result.match_type);
    }

    for (rel, target) in atlas.related("function.jux") {
        println!("{:?} -> {}", rel.relation, target.id());
    }

    Ok(())
}
```

When working inside an Atlas checkout (or another directory containing `data/`
and `sources/`), `Atlas::open(".")` loads the canonical files directly:

```rust
use strudel_atlas::{Atlas, SearchFilters};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let atlas = Atlas::open(".")?;

    let entity = atlas.get("function.jux").expect("known entity");
    println!("{}: {}", entity.id(), entity.common().name);

    for result in atlas.search("jux", &SearchFilters::default(), 20) {
        println!("{} ({:?})", result.entity_id, result.match_type);
    }

    for (rel, target) in atlas.related("function.jux") {
        println!("{:?} -> {}", rel.relation, target.id());
    }

    Ok(())
}
```

`Atlas::from_json(&text)` and `Atlas::from_entities(vec)` build the same lookup and search indexes from in-memory records; they have no source catalog, manifest or domain index. `embedded::open()` uses `Atlas::from_json_with_metadata` so provenance and manifest queries work too, and `embedded::DATASET_JSON`, `embedded::SOURCES_JSON` and `embedded::MANIFEST_JSON` are available as constants. Set `default-features = false` to omit the embedded artifacts and supply your own dataset JSON.

The `atlas` CLI installed from crates.io works offline from any directory for read-only commands using the embedded dataset (`root: embedded` in `dataset info`). Directory-backed maintenance commands (`validate`, `candidates`, `ingest`) need `--root <PATH>` pointing to an Atlas checkout.

`Atlas` also provides alias resolution (`resolve_alias`, `alias_targets`), filtered iteration (`by_type`, `by_package`, `by_category`, `by_tag`, `by_verification`, `by_domain`, `by_version`), and direct search helpers (`find_by_id`, `find_by_name`, `prefix_search`, `fuzzy_search`). Errors are explicit via `AtlasError`. See [docs/rust-api.md](docs/rust-api.md) for the API contract.

## Repository layout

| Path | Contents |
| --- | --- |
| `data/` | Canonical dataset: one JSON file per entity, grouped by domain (`functions/`, `methods/`, `mini-notation/`, `packages/`, `concepts/`, `synthesis/`, `effects/`, `tonal/`, `samples/`, `protocols/`, `examples/`). `manifest.json` declares the dataset and schema versions. |
| `sources/sources.json` | Source catalog referenced by entity `sources` fields. |
| `sources/strudel-guides-current.json` | Pinned snapshot of 26 official `strudel.cc` guide pages used by `atlas ingest-guides`. |
| `schemas/` | Versioned JSON Schemas for common metadata and entity types. |
| `src/` | Library modules (`model`, `atlas`, `search`, `validation`, `export`, `ingestion`, `maintenance`) and the `atlas` binary. |
| `candidates/` | Staging area for unreviewed ingestion candidates; empty after promotion. `atlas ingest` writes them, `atlas candidates validate` checks them and `atlas candidates promote --apply` moves reviewed records into `data/`. |
| `generated/` | Reproducible, generated exports: `dataset.json`, `dataset.compact.json`, `reference.md`, `dataset.meta.json` (version and counts) and `sources.json` (licenses and attribution). Do not edit by hand. |
| `tests/` | Unit-style fixture tests plus integration tests for loading, validation, search, CLI, exports, maintenance and performance. |
| `docs/` | Topic documentation, the [implementation roadmap](docs/roadmap.md), and [architecture decision records](docs/decisions/README.md). |

The canonical data lives in `data/`; `generated/` is derived output. JSON Schemas are external contracts — typed Serde deserialization performs validation at load time, without a runtime schema dependency.

## Exports and consumers

`generated/dataset.json` is the primary offline data source for consumers such as a Neovim inspector or an LSP: they read Atlas knowledge without embedding a reference database of their own. The optional `embedded-data` feature exposes this artifact, the source catalog and the manifest as compile-time constants so standalone consumers do not need build-time paths into this checkout. Exports are deterministic and preserve entity IDs. Editor-specific behavior (buffers, keymaps, hover, completion) belongs to the consumer, not to Atlas. See [docs/integrations.md](docs/integrations.md) and [docs/INTEGRATION_TASKS.md](docs/INTEGRATION_TASKS.md).

## Development

```sh
make help        # list all targets
make check       # cargo check
make test        # cargo test
make generate    # regenerate committed exports from data/ and sources/
make verify      # fmt-check, lint, check, test, doc-check
make doc         # build Rust API docs
make doc-check   # build API docs with warnings and broken links as errors
```

Ingestion treats upstream content as untrusted: candidates are normalized and validated before promotion, provenance is preserved, upstream prose and examples are credited on each record, and examples are displayed but never executed. Verification values are recorded honestly (for example, `documentation_derived` is not presented as independently verified). Candidate review is a manual task; `atlas candidates promote` is a dry run by default and only writes to `data/` with `--apply`. See [docs/ingestion.md](docs/ingestion.md), [docs/provenance.md](docs/provenance.md) and [docs/validation.md](docs/validation.md).

## Known limitations

- Version-aware queries are not implemented; version strings are currently opaque metadata.
- `atlas validate` runs full dataset checks; three upstream aliases shared by a function and method of the same name (`density`, `seg`, `sparsity`) are reported as expected warnings; see [validation.md](docs/validation.md).
- Maintenance change detection compares canonical JSON values, not just IDs; if both sides are available, the crate packages offline with `cargo package --allow-dirty --offline`.
- Thirteen entities absent from the latest upstream docs remain `documentation_derived` with unknown version status; their IDs and rationale are in [provenance.md](docs/provenance.md) and [roadmap.md](docs/roadmap.md).
- Search is local and deterministic (exact, alias, prefix, Levenshtein fuzzy, symbol, category, package, description and example matching). No embeddings, external search services or database backend are used.
- Shell completions are generated but not installed automatically.

## License

AGPL-3.0-or-later, the same license used by Strudel packages. See [LICENSE](LICENSE).
