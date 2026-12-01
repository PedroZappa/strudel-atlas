# Integration tasks for Strudel Atlas consumers

This file lists implementation work that belongs to *consumer* projects, not to Atlas core. Atlas already provides the data, query API, exports, and CLI needed for these integrations.

## Neovim plugin (external project)
- Consume generated `generated/dataset.json` as the primary data source.
- Implement cursor-aware reference lookup using entity IDs/names from Atlas.
- Implement symbol inspection, function documentation, parameter info, Mini-Notation reference.
- Implement related-entity navigation, example retrieval, package information, search.
- Provide contextual help using Atlas descriptions and examples.
- Keep all UI, buffers, keymaps, and cursor tracking in the plugin; Atlas must remain editor-independent.
- Add integration tests for offline queries and responsiveness.

## Strudel LSP (external consumer)
- Consume Atlas for hover documentation, completion documentation, signature help, and contextual reference lookup.
- Use Atlas for related-symbol navigation, semantic explanations, and version-aware diagnostics.
- Keep document parsing, symbol resolution, semantic analysis, and diagnostics in the LSP.
- Avoid duplicating canonical reference data in the LSP.
- Add integration tests for offline Atlas queries.

## Formatter LSP / editor tooling
- Use Atlas metadata only where documentation or syntax reference is useful.
- Do not make formatter behavior depend on Atlas.
- Preserve the existing formatter LSP boundary.

## Distribution and maintenance
- Generate and publish `generated/dataset.json`, `dataset.compact.json`, and `reference.md`.
- Document export contracts and version compatibility.
- Add automated source monitoring and change reports when needed.

## Deferred core items
- Packaged/embedded dataset loading (only if a concrete distribution requirement appears).
- Database backends, MCP, or local services (only if justified).
- Additional ecosystem domains (synthesis, effects, samples, etc.) after schema/source strategy is defined.
