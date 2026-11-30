# Overview and principles

## Purpose

Strudel Atlas is a standalone, structured, searchable, version-aware knowledge and reference system for the entire Strudel ecosystem.

It must provide a unified knowledge foundation that can be consumed by:

- Human users.
- Neovim plugins.
- Strudel LSP servers.
- Tree-sitter integrations.
- Mini-Notation parsers.
- Formatters.
- CLI tools.
- External editor integrations.
- Documentation generators.
- AI-assisted development tools.
- Future applications requiring structured Strudel knowledge.

Strudel Atlas must not be coupled to any specific editor, parser, language server, formatter or application.

## Core philosophy

**One canonical knowledge source. Multiple consumers.**

Atlas owns reference information and knowledge organization.

Consumers own their respective implementation behavior.

For example:

- Tree-sitter owns syntax recognition.
- Mini-Notation parsers own parsing.
- Formatters own formatting decisions.
- LSP servers own language-context analysis.
- Neovim plugins own editor interactions.
- Atlas owns the reference knowledge, semantic descriptions, relationships, provenance, metadata and retrieval.

## Primary objectives

1. Build a comprehensive Strudel knowledge model.
2. Maintain accurate, structured reference information.
3. Support deterministic and flexible search.
4. Provide a stable Rust API.
5. Provide language-independent data exports.
6. Build a useful CLI.
7. Support version-aware information.
8. Preserve source provenance and licensing metadata.
9. Integrate with existing Strudel tooling.
10. Support automated upstream change detection and maintenance.

## Non-goals

Atlas is not intended to:

- Implement the Strudel runtime.
- Execute Strudel code.
- Produce or process audio.
- Replace Strudel.
- Replace the Strudel REPL.
- Replace official documentation.
- Implement a new JavaScript interpreter.
- Replace Tree-sitter.
- Replace the Mini-Notation parser.
- Replace the LSP.
- Implement a formatter.
- Become an editor-specific plugin.
- Require a server for basic functionality.
- Introduce an AI dependency for ordinary reference queries.

These boundaries must be preserved unless a future, explicitly approved specification changes them.

## Final project principle

Strudel Atlas must be a dependable, independent knowledge foundation for the Strudel ecosystem.

Build the knowledge model before the interfaces.

Build the query engine before consumer-specific implementations.

Preserve correctness over completeness.

Preserve simplicity over architectural fashion.

Preserve source provenance and version context.

Never allow integrations to create competing definitions of Strudel knowledge.

**The goal is not merely to document Strudel. The goal is to create structured, reusable, verifiable Strudel knowledge that can power an entire ecosystem of tools.**
