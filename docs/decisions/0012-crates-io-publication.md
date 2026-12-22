# 0012 — crates.io publication

- Status: Accepted
- Date: 2026-12-22

## Context

External consumers such as `strudel-mcp` need a lightweight way to consume Atlas reference knowledge without maintaining their own copy of the canonical dataset. ADR-0005 keeps the library and CLI in one crate. `docs/roadmap.md` left the release channel open as "publish Atlas or vendor it (MCP D-03)". The `embedded-data` feature already exposes the committed dataset, source catalog and manifest as compile-time constants for standalone consumers.

## Decision

Publish `strudel-atlas` to crates.io as the distribution channel for external consumers.

- The `embedded-data` feature is enabled by default; library consumers call `embedded::open()` or read `embedded::DATASET_JSON`, `embedded::SOURCES_JSON` and `embedded::MANIFEST_JSON`, and may set `default-features = false` to omit the embedded artifacts.
- `embedded::open()` populates the source catalog and manifest via `Atlas::from_json_with_metadata`.
- Directory-backed `Atlas::open(root)` remains documented for Atlas checkouts. The CLI falls back to the embedded dataset for read-only commands when no `data/` directory is present, and rejects directory-backed maintenance commands (`validate`, `candidates`, `ingest`) with a clear `--root` error.
- `Cargo.toml` declares `rust-version = "1.85"`, `documentation = "https://docs.rs/strudel-atlas"` and the existing SPDX license, description, repository, homepage, readme, keywords and categories.
- Publication requires passing `make verify`, `atlas validate` and `cargo publish --dry-run`, plus explicit maintainer sign-off on upstream licensing and `cargo login`.

## Alternatives

1. **Vendor the checkout or generated JSON exports in each consumer.** No crates.io account or release process, but every consumer carries a copy of the dataset and update discipline.
2. **Publish a separate data-only crate or a CLI-only crate.** Cleaner dependency boundaries, but adds workspace and release complexity without a demonstrated need (ADR-0005).
3. **Serve the dataset from a local daemon or remote service.** Contradicts the offline-first architecture and adds operational requirements for ordinary reference queries.

## Rationale

crates.io gives consumers a versioned, reproducible dependency with the dataset bundled through `embedded-data`, while Atlas keeps one canonical source in this repository. The package verifies cleanly at 761 files / 5.3 MiB unpacked, well within crates.io limits, and the crate name is available.

## Consequences

- Publishing a version is irreversible: the same `version` cannot be re-uploaded, so version bumps are required for subsequent releases.
- Bundled upstream-derived data and credited prose are redistributed with the crate; attribution and AGPL-3.0-or-later compatibility must be confirmed before uploading.
- `embedded-data` embeds the generated dataset in the consumer's binary; consumers that do not need bundled data can set `default-features = false` and supply their own JSON.
- The installed `atlas` binary works offline for read-only queries from any directory; maintenance commands still require a checkout root.
