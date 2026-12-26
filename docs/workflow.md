# Documentation, agent workflow and definition of done

## Documentation requirements

Maintain documentation for:

- Project overview.
- Architecture.
- Data model.
- Schema.
- Entity IDs.
- Relationship types.
- Verification status.
- Provenance.
- Versioning.
- Ingestion.
- Search.
- API.
- CLI.
- Exports.
- Integrations.
- Development workflow.
- Limitations.

Documentation must accurately reflect the implemented system.

Planned features must be clearly labeled as planned.

Do not create large documentation structures that have no corresponding implementation or design need.

## Agent workflow and permissions

All development agents must follow the project `AGENTS.md`.

Before beginning a task:

1. Read the relevant specifications.
2. Inspect existing implementation.
3. Identify the affected components.
4. Avoid duplicating existing functionality.
5. Establish a plan for substantial work.
6. Identify assumptions and risks.

During implementation:

- Stay within the requested scope.
- Prefer straightforward solutions.
- Maintain architectural boundaries.
- Validate changes.
- Add tests.
- Update documentation.

After implementation:

- Run relevant tests.
- Run validation.
- Review changes.
- Report limitations.
- Do not claim completion without verification.

## Common development commands

The repository includes a `Makefile` as a stable command surface for common Rust workflows:

- `make help` — list available targets.
- `make check` — type-check the library.
- `make test` — run Rust tests (`TEST_FILTER=<pattern>` to narrow).
- `make fmt` / `make fmt-check` — format or verify formatting.
- `make lint` — run Clippy with warnings as errors.
- `make verify` — run formatting, lint, type-check, and tests.
- `make doc` — build Rust API docs.
- `make clean` — remove Cargo build artifacts.

### Approval requirements

Explicit approval is required before:

- Installing software or dependencies.
- Running commands requiring sudo.
- Deleting files or directories.
- Database migrations.
- Running untrusted scripts.
- Installing or executing untrusted plugins.
- Any modifying Git command.

Each modifying Git command requires its own explicit approval.

Read-only Git commands are permitted.

Never commit unless explicitly requested.

Do not assume approval for one command authorizes another.

## Definition of done

A task is complete when:

- Requirements are satisfied.
- The implementation is consistent with the architecture.
- Code is maintainable.
- Data is validated.
- Errors are handled explicitly.
- Relevant tests have been executed.
- Documentation is updated.
- No known regressions remain.
- Limitations are documented.
- Completion claims are supported by actual verification.

For reference data:

- Schema validation passes.
- IDs are valid.
- Relationships are valid.
- Provenance is present where required.
- Verification status is honest.
- Version information is not fabricated.
- Examples are correct or clearly marked unverified.

## Publishing to crates.io

Publishing is a maintainer-only operation and requires an explicit release decision (see `docs/roadmap.md`).

1. Confirm `Cargo.toml` metadata (`name`, `version`, `description`, `license`, `repository`, `documentation`, `readme`, `keywords`, `categories`) and that `LICENSE` matches the declared SPDX license.
2. Confirm redistribution rights and attribution for bundled upstream source excerpts in `sources/` and credited entity prose/examples (`docs/provenance.md`).
3. Run the full gate: `make verify`, `cargo test --all-features`, and `cargo run -- validate`.
4. Verify the package: `cargo publish --dry-run` (checks packaging, metadata and a clean verification build).
5. Authenticate with `cargo login <token>` using a crates.io token with publish permission.
6. Run `cargo publish`. Publishing a version is irreversible: the same `version` cannot be re-uploaded, so bump `Cargo.toml` before a subsequent release.

Consumers of the published crate can call `embedded::open()` directly (`embedded-data` is enabled by default) without a runtime `data/` directory; `Atlas::open(".")` expects a checkout with `data/` and `sources/` in the working directory. The `atlas` binary installed from crates.io falls back to the embedded dataset for read-only commands and needs `--root <PATH>` only for directory-backed maintenance commands (`validate`, `candidates`, `ingest`, `ingest-guides`).
