# Integrations

## Neovim integration

### Role

Neovim is the first major integration target.

Atlas must enable a Strudel Inspector experience inside Neovim without owning the editor interface.

### Inspector capabilities

The future Neovim integration should support:

- Cursor-aware reference lookup.
- Symbol inspection.
- Function documentation.
- Parameter information.
- Mini-Notation reference.
- Related entities.
- Example retrieval.
- Package information.
- Search.
- Contextual help.

### Integration boundary

Atlas must not implement:

- Floating windows.
- Neovim buffers.
- Keymaps.
- Cursor tracking.
- Lua UI.
- Editor state.
- Editor-specific commands.

These belong to the Neovim plugin.

### Consumption methods

Evaluate the following options:

1. Generated local JSON dataset.
2. Atlas CLI queries.
3. Rust library integration through a compatible interface.
4. Future local service.

Start with the simplest method that meets actual integration requirements.

Do not require a local daemon.

Do not require Lua to embed Rust.

The Neovim integration must remain lightweight.

## LSP integration

### Role

Atlas provides reference knowledge to the Strudel LSP.

The LSP owns:

- Document parsing.
- Context.
- Symbol resolution.
- Semantic analysis.
- Editor communication.
- Diagnostics.
- Completion.
- Hover.

Atlas provides:

- Documentation.
- Signatures.
- Parameters.
- Aliases.
- Related entities.
- Package information.
- Semantic descriptions.
- Version metadata.

### Integration capabilities

The LSP should eventually use Atlas for:

- Hover.
- Completion documentation.
- Signature help.
- Contextual reference lookup.
- Semantic explanations.
- Related-symbol navigation.
- Version-aware diagnostics.

Atlas must not duplicate the LSP's semantic engine.

## Tree-sitter, Mini-Notation parser and formatter

### Tree-sitter

Atlas may provide syntax-related reference metadata.

It must not own or replace the Tree-sitter grammar.

Use explicit mappings between Atlas entities and Tree-sitter node types.

### Mini-Notation parser

The dedicated Mini-Notation parser owns parsing and AST generation.

Atlas provides:

- Operator descriptions.
- Operand rules.
- Semantic information.
- Examples.
- Related syntax.
- Version information.

Do not assume that the parser's internal AST is identical to Atlas's data model.

### Formatter

The formatter owns formatting behavior.

Atlas may be used to provide syntax documentation and metadata, but the formatter must not depend on Atlas for basic formatting decisions unless a specific requirement justifies it.

Avoid creating circular dependencies between Atlas, parser, formatter and LSP.

## External integrations

### Future integration targets

The architecture must accommodate:

- Other editors.
- IDEs.
- External CLI tools.
- Documentation generators.
- AI-assisted development tools.
- MCP-compatible interfaces.
- External applications.

### Integration principles

- Consumers must not require access to canonical source files.
- Public exports must remain language-independent.
- Entity IDs must remain stable.
- Query behavior must be documented.
- Version information must be accessible.
- Provenance must be preserved where relevant.

### MCP

MCP support is an external consumer, not a core requirement. The library must not depend on MCP.

Implemented consumption contract: the `embedded-data` feature is enabled by default; use `embedded::DATASET_JSON`, `embedded::SOURCES_JSON`, `embedded::MANIFEST_JSON` or `embedded::open()` (which includes the source catalog and manifest). These compile-time constants let a consumer build a standalone binary without an `include_str!` path into the Atlas checkout. Set `default-features = false` to omit them. `strudel-mcp` uses this contract.

## Neovim integration contract

### Consumption method
Primary: generated JSON export at `generated/dataset.json` (offline, no daemon).
Atlas remains editor-independent; Neovim owns UI/cursor tracking/keymaps.

### Supported lookups
- Entity by ID or alias: `Atlas::get` / `resolve_alias`.
- Search: `Atlas::search` with filters.
- Related entities: `Atlas::related`.
- Package info: `by_package`.
- Mini-Notation reference: entities with `entity_type` mini_notation_* and `symbol`.
- Examples: entity `examples` arrays.

### Query expectations
- All queries are local and synchronous.
- Missing entities return `None` (no panic).
- Results are deterministic.

## LSP integration contract

### Atlas-provided metadata
- Documentation and signatures via `Atlas::get` / `resolve_alias`.
- Parameter information from function/method records.
- Aliases and related entities via `related`.
- Package metadata via `by_package`.
- Version metadata from `VersionMetadata`.

### Consumption method
Primary: generated JSON (`generated/dataset.json`) or library API. No daemon required.

### Boundaries
- Atlas must not duplicate LSP semantic engine.
- LSP context remains owned by LSP.
- Atlas remains editor-independent.
