# Strudel Atlas — Complete Implementation Specification

**Project:** Strudel Atlas  
**Implementation language:** Rust  
**Knowledge format:** JSON  
**Distribution:** Hybrid (library, CLI, local datasets, generated exports)  
**Initial integration target:** Neovim Strudel tooling ecosystem  
**Scope:** Complete Strudel ecosystem reference  
**Development strategy:** Progressive implementation, complete architectural scope

---

# 1. PROJECT OVERVIEW

## 1.1 Purpose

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

## 1.2 Core philosophy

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

## 1.3 Primary objectives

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

## 1.4 Non-goals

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

---

# 2. ARCHITECTURAL OVERVIEW

## 2.1 Architecture

The system must follow a layered architecture.

    Upstream Sources
          |
          v
    Source Discovery
          |
          v
    Extraction
          |
          v
    Normalization
          |
          v
    Validation
          |
          v
    Canonical Knowledge Dataset
          |
          v
    Indexing and Query Engine
          |
          +----------------------+
          |          |           |
          v          v           v
       Rust API    CLI       Data Exports
          |          |           |
          +----------+------------+
                     |
                     v
               External Consumers
        Neovim / LSP / Parser / Formatter /
        AI Tools / Other Applications

## 2.2 Architectural requirements

- Each layer must have a clearly defined responsibility.
- Data flow must be explicit.
- Canonical data must be independent of generated indexes.
- The query engine must be independent of CLI presentation.
- The library must not depend on editor-specific implementations.
- The CLI must consume the public library API.
- External consumers must not require Rust to consume JSON exports.
- No layer may silently redefine the responsibility of another layer.

## 2.3 Initial architecture

Implement a modular Rust workspace only where module boundaries and independent compilation justify it.

Do not create a large number of crates merely for the appearance of modularity.

Initially, a single library crate with well-separated modules is acceptable. Split into additional crates when a concrete benefit is established, such as:

- Independent dependency management.
- A genuinely separate public interface.
- A different compilation or distribution requirement.
- A substantial isolated subsystem.

---

# 3. TECHNOLOGY REQUIREMENTS

## 3.1 Language

Use stable Rust.

Use the current stable Rust toolchain available during development.

Do not use nightly-only features unless a documented requirement justifies them.

## 3.2 Data format

JSON is the canonical machine-readable knowledge format.

The data model must remain language-independent.

## 3.3 Schema validation

Use JSON Schema to formally describe canonical entity records and relevant dataset structures.

Schemas must be versioned.

Schema changes must be deliberate and validated against existing data.

## 3.4 Serialization

Use Serde for serialization and deserialization.

Prefer explicit and understandable serialization behavior.

Do not expose implementation-specific Rust representations as the canonical JSON contract without reviewing their compatibility implications.

## 3.5 CLI

Implement a standalone command-line interface using an appropriate Rust CLI framework.

The CLI must be able to operate against the locally available Atlas dataset without requiring a network connection.

## 3.6 Search

Implement local structured search.

Start with deterministic search mechanisms:

- Exact lookup.
- Alias lookup.
- Prefix search.
- Case-insensitive matching.
- Fuzzy matching.
- Category filtering.
- Package filtering.
- Entity-type filtering.
- Relationship lookup.

Do not introduce embeddings, external search services or vector databases in the initial implementation.

## 3.7 Storage

Use a version-controlled file-based knowledge repository.

Do not introduce SQLite, PostgreSQL, Redis or other database infrastructure initially.

The architecture may support future alternative storage backends, but no database abstraction should be created without a concrete use case.

## 3.8 Dependencies

Prefer a small, well-maintained dependency set.

Evaluate each dependency for:

- Necessity.
- Maintenance status.
- Licensing.
- Security.
- Complexity.
- Compatibility.
- Compilation cost.
- Runtime cost.

Do not add dependencies without justification.

Installing new dependencies requires approval under the project's permission policy.

---

# 4. CANONICAL KNOWLEDGE MODEL

## 4.1 General entity model

All reference entities must have a stable identity and a defined type.

The model should share common metadata while allowing domain-specific records.

Required common fields:

- `id`
- `entity_type`
- `name`
- `description`
- `aliases`
- `categories`
- `tags`
- `package`
- `sources`
- `relationships`
- `verification`
- `version`
- `schema_version`

Optional fields should be omitted when genuinely unavailable or represented explicitly when their absence has semantic meaning.

Never fabricate default values for missing upstream information.

## 4.2 Entity types

The initial schema architecture must accommodate:

### Language

- Function.
- Method.
- Syntax construct.
- Operator.
- Parameter.
- Type.
- Expression.
- Language feature.

### Pattern and Mini-Notation

- Mini-Notation operator.
- Mini-Notation construct.
- Pattern operation.
- Pattern transformation.
- Timing construct.
- Conditional construct.

### Ecosystem

- Package.
- Module.
- Integration.
- Protocol.
- Output backend.

### Audio

- Synthesizer.
- Oscillator.
- Instrument.
- Sample.
- Sample bank.
- Effect.
- Filter.
- Envelope.
- Modulator.

### Music theory

- Note.
- Scale.
- Chord.
- Interval.
- Voicing.
- Tuning system.

### Educational

- Concept.
- Technique.
- Recipe.
- Example.
- Tutorial.
- Workflow.

Not all entity types must have independent schemas immediately. Shared schemas and discriminated entity types may be used where they provide clean validation and extensibility.

Do not force all entities into one overly generic structure.

## 4.3 Stable identifiers

Entity IDs must be stable, unique and independent of display names.

Examples:

    function.sound
    function.note
    function.jux
    operator.mini.sequence
    operator.mini.euclidean
    package.core
    package.mini
    effect.delay
    concept.pattern
    recipe.generative-bassline

These examples establish a naming convention only.

The exact identifier policy must be documented and enforced.

Requirements:

- IDs must be unique.
- IDs must not depend on array position.
- IDs must not be generated randomly.
- Display-name changes must not automatically change IDs.
- Aliases must not create duplicate canonical entities.
- IDs must not collide across domains.
- Renames must preserve identity where possible.

## 4.4 Function and method records

Function and method records should support:

- Canonical name.
- Invocation kind.
- Signature.
- Package ownership.
- Description.
- Extended documentation.
- Parameter definitions.
- Return information.
- Default values.
- Constraints.
- Aliases.
- Examples.
- Related entities.
- Source references.
- Version availability.
- Deprecation information.
- Verification status.

Invocation kinds must distinguish at least:

- Global function.
- Pattern method.
- Function alias.
- Higher-order function.
- Control function.
- Runtime-specific function, where appropriate.

Do not assume that a method and a global function with similar names are equivalent.

## 4.5 Parameters

Parameter records or embedded parameter definitions should support:

- Name.
- Type.
- Description.
- Required status.
- Default value.
- Valid range.
- Accepted alternatives.
- Pattern compatibility.
- Units.
- Constraints.
- Examples.

Parameter types must be able to express concepts such as:

- Number.
- String.
- Boolean.
- Pattern.
- Function.
- Array.
- Object.
- Union types.
- Domain-specific types.

Do not assume all parameter ranges are numeric or that all numeric values have fixed limits.

## 4.6 Mini-Notation records

Mini-Notation must be treated as an independent knowledge domain.

Each construct should support:

- Stable ID.
- Symbol or textual syntax.
- Canonical name.
- Category.
- Description.
- Extended semantics.
- Operand rules.
- Constraints.
- Nesting rules.
- Precedence where applicable.
- Associativity where applicable.
- Parser/grammar mapping.
- AST mapping where applicable.
- Examples.
- Related constructs.
- Version availability.
- Sources.
- Verification status.

The model must distinguish:

- Lexical symbols.
- Structural constructs.
- Operators.
- Modifiers.
- Tokens.
- Operand-bearing expressions.
- Pattern-level semantics.

Do not assume that a Tree-sitter node name is the canonical semantic identity.

Use explicit mappings between parser-specific node types and Atlas entity IDs.

## 4.7 Package records

Package entities must support:

- Canonical package name.
- Package identifier.
- Description.
- Responsibility.
- Upstream repository.
- Version.
- Dependencies.
- Exports where verified.
- Related packages.
- Documentation links.
- Sources.
- Maintenance status.

The package catalog must reflect the upstream ecosystem.

Do not hardcode a permanently fixed package list into the query engine.

Package metadata must be data-driven.

## 4.8 Audio and synthesis entities

The system must accommodate structured records for:

- Synthesizers.
- Oscillators.
- Sound generators.
- Samples.
- Sample banks.
- Effects.
- Filters.
- Envelopes.
- Modulation.
- Audio controls.
- Spatialization.

Where relevant, these records should support:

- Parameter definitions.
- Signal behavior.
- Audio domain.
- Control domain.
- Routing.
- Dependencies.
- Usage examples.
- Related entities.
- Source references.

Avoid treating every audio entity as a function. Effects, synthesis concepts, samples and controls may require different representations.

## 4.9 Music theory entities

The reference must accommodate:

- Scales.
- Chords.
- Notes.
- Intervals.
- Voicings.
- Tuning systems.
- Harmonic concepts.
- Transposition.
- Arpeggiation.

These records should support relationships to the relevant Strudel functions and syntax.

## 4.10 Recipe and example records

Recipes are practical, compositional examples.

They must support:

- Name.
- Purpose.
- Description.
- Code.
- Complexity.
- Required concepts.
- Functions used.
- Packages required.
- Tags.
- Source attribution.
- Version compatibility.
- Expected behavior, when verified.

Recipes must not be confused with API examples.

API examples demonstrate an individual entity.

Recipes demonstrate combinations of entities in practical musical or technical situations.

---

# 5. RELATIONSHIP MODEL

## 5.1 Requirements

Relationships must be explicit, typed and validated.

The system must support:

- Related entity.
- Alias of.
- Belongs to package.
- Uses entity.
- Requires entity.
- Extends entity.
- Implements concept.
- Syntax for.
- Parsed as.
- Example of.
- Replacement for.
- Deprecated in favor of.
- Introduced in version.
- Removed in version.

Only introduce relationship types when their meaning is clear and useful.

## 5.2 Relationship integrity

Validation must detect:

- Missing targets.
- Invalid IDs.
- Duplicate relationships.
- Invalid relationship types.
- Unintended cycles in relationships where cycles are prohibited.
- Self-references where inappropriate.
- Contradictory replacement relationships.

Do not prohibit cycles indiscriminately. Some knowledge relationships are naturally cyclic.

## 5.3 Relationship retrieval

The query API must support retrieving related entities.

Consumers should be able to ask:

- What is related to this function?
- What operators belong to this category?
- What functions implement this concept?
- What package owns this function?
- What examples use this function?
- What concepts relate to this operator?
- What alternatives exist?

---

# 6. PROVENANCE, VERIFICATION AND LICENSING

## 6.1 Source records

Every externally derived record must maintain source information.

A source record should accommodate:

- Source ID.
- Source name.
- Source URL.
- Source type.
- Publisher or project.
- Upstream package.
- Upstream version.
- Retrieval information.
- Relevant license.
- Attribution requirements.

## 6.2 Source types

Support source categories such as:

- Official reference.
- Official tutorial.
- Official workshop.
- Upstream source code.
- Package manifest.
- Official repository.
- Community documentation.
- Third-party documentation.
- Project-authored explanation.

## 6.3 Verification status

Verification statuses must include, at minimum:

- Verified.
- Documentation-derived.
- Source-verified.
- Partially verified.
- Unverified.
- Deprecated.
- Unknown.

The meaning of these statuses must be documented.

Verification must never be implied merely because a record was ingested automatically.

## 6.4 Discrepancies

When official documentation and source code disagree:

- Preserve source references to both.
- Identify the discrepancy.
- Do not silently overwrite one source with another.
- Mark the record appropriately.
- Investigate the discrepancy when possible.
- Record the resolution and its rationale.

## 6.5 Licensing

Atlas must preserve appropriate attribution and license metadata.

Before redistributing imported documentation or examples:

- Inspect the source license.
- Confirm redistribution rights.
- Preserve required attribution.
- Record source information.
- Avoid importing large copyrighted documentation blocks unnecessarily.

Prefer original descriptions and metadata where feasible.

---

# 7. VERSION-AWARE KNOWLEDGE

## 7.1 Version model

The reference must be designed for version-aware queries from the beginning.

Support:

- Strudel release/version.
- Package version.
- Entity introduction.
- Entity deprecation.
- Entity removal.
- Signature changes.
- Behavior changes.
- Version-specific examples.
- Compatibility information.

Do not assume the Strudel ecosystem uses a single version number for all packages.

## 7.2 Unknown versions

Version information must be allowed to be unknown.

Do not infer version introduction or removal from the first time a function is encountered in scraped documentation.

## 7.3 Version query behavior

The query API must eventually support requests such as:

- Is this function available in version X?
- What changed between versions X and Y?
- Which functions were deprecated?
- Which functions were removed?
- What signature is valid in a specific version?
- Which examples are compatible with a specific version?

Version-aware functionality may be progressively implemented, but the schema must not require a redesign to support it.

---

# 8. SOURCE INGESTION SYSTEM

## 8.1 Purpose

The ingestion system is responsible for retrieving external information and transforming it into candidate canonical knowledge.

It must not be allowed to bypass validation or directly corrupt canonical datasets.

## 8.2 Ingestion stages

Implement a pipeline containing:

1. Source discovery.
2. Retrieval.
3. Extraction.
4. Normalization.
5. Entity identification.
6. Duplicate detection.
7. Provenance attachment.
8. Validation.
9. Review or acceptance.
10. Dataset publication.

## 8.3 Initial source priorities

Prioritize:

1. Official Strudel reference.
2. Official Strudel source repository.
3. Official package manifests and metadata.
4. Official tutorials.
5. Official workshops and educational material.
6. Official technical manuals.
7. Other sources when necessary to cover gaps.

Community sources must be clearly identified as such.

## 8.4 Ingestion safety

- Do not execute ingested content.
- Treat external content as untrusted.
- Do not blindly import arbitrary JSON.
- Validate extracted records.
- Preserve provenance.
- Detect malformed content.
- Detect conflicting identifiers.
- Detect duplicates.
- Report unsupported structures.
- Do not silently discard information.

## 8.5 Initial ingestion scope

The initial ingestion implementation should focus on a manageable, verifiable set:

- Official package catalog.
- Core API reference.
- Mini-Notation reference.
- Function and method definitions.
- Parameters.
- Aliases.
- Examples.
- Source metadata.

Other domains should be progressively added.

## 8.6 Manual review support

The ingestion system must support candidate data and review workflows.

It should be possible to distinguish:

- New candidate entities.
- Existing records needing updates.
- Conflicting records.
- Unverified records.
- Records accepted into the canonical dataset.

Do not build an elaborate web-based review interface in the initial phases.

A CLI-based inspection and review workflow is sufficient initially.

---

# 9. VALIDATION ENGINE

## 9.1 Responsibilities

The validation engine must verify canonical knowledge before publication.

## 9.2 Schema validation

Validate:

- Entity structure.
- Required fields.
- Types.
- Enumerated values.
- Version metadata.
- Source metadata.
- Relationship structure.
- Domain-specific constraints.

## 9.3 Dataset validation

Validate:

- ID uniqueness.
- Alias consistency.
- Relationship integrity.
- Missing targets.
- Duplicate records.
- Conflicting metadata.
- Invalid package ownership.
- Source integrity.
- Version consistency.
- Dataset completeness against declared requirements.

## 9.4 Validation reporting

Validation output must include:

- Severity.
- Error or warning code.
- Entity ID where applicable.
- Field or location.
- Explanation.
- Suggested resolution when practical.

Validation severity:

- Error.
- Warning.
- Information.

Errors must prevent publication of an invalid dataset.

Warnings must be visible and explainable.

Informational results must not be treated as failures.

## 9.5 Validation modes

Support:

- Single-record validation.
- Dataset validation.
- Schema validation.
- Relationship validation.
- Full validation.
- CI validation.

---

# 10. SEARCH AND QUERY ENGINE

## 10.1 Core requirements

Implement a reusable search and query engine in Rust.

It must be usable from the library, CLI and future integrations.

## 10.2 Search operations

### Exact lookup

Find an entity by canonical ID or exact name.

### Alias lookup

Resolve an alias to its canonical entity.

### Prefix search

Search names and identifiers using prefixes.

### Fuzzy search

Support approximate spelling and typo tolerance.

### Filtered search

Filter by:

- Entity type.
- Domain.
- Category.
- Package.
- Tags.
- Verification status.
- Version compatibility.

### Relationship search

Retrieve related entities based on typed relationships.

### Symbol search

Search Mini-Notation and other symbolic constructs.

Symbol search must handle special characters without treating them as ordinary punctuation that gets discarded.

### Example search

Search code examples and recipes where appropriate.

Example searching may be implemented separately from entity search if doing so improves clarity or ranking.

## 10.3 Search ranking

Search ranking should prioritize:

1. Exact canonical ID.
2. Exact name.
3. Exact alias.
4. Prefix match.
5. Strong fuzzy match.
6. Category or package match.
7. Description match.
8. Example match.
9. Relationship-derived match.

The ranking must be deterministic.

## 10.4 Search result model

Search results must include sufficient metadata:

- Entity ID.
- Canonical name.
- Entity type.
- Description or summary.
- Match type.
- Match score, if relevant.
- Relevant category.
- Package.
- Verification status.

Do not expose arbitrary internal ranking implementation details as a stable public contract.

## 10.5 Search performance

Search should be fast for the expected size of a comprehensive Strudel reference dataset.

Do not prematurely optimize.

Benchmark the real dataset before introducing complex indexing.

---

# 11. RUST LIBRARY

## 11.1 Purpose

The Rust library is the primary programmatic interface to Atlas.

It must provide:

- Dataset loading.
- Dataset validation.
- Entity lookup.
- Search.
- Alias resolution.
- Relationship retrieval.
- Filtering.
- Version-aware queries.
- Export access.

## 11.2 Public API

The API must be intentionally designed.

Possible API capabilities:

    Atlas::open(...)
    Atlas::from_dataset(...)
    Atlas::get(...)
    Atlas::search(...)
    Atlas::resolve_alias(...)
    Atlas::related(...)
    Atlas::by_package(...)
    Atlas::by_category(...)
    Atlas::validate(...)
    Atlas::export(...)

These names are illustrative. OpenCode must design the actual API according to Rust idioms, usability and compatibility.

## 11.3 API requirements

- Explicit error types.
- Predictable result types.
- No hidden network requests.
- No implicit dataset mutation.
- No arbitrary code execution.
- Clear loading behavior.
- Stable IDs.
- Well-defined filtering.
- Deterministic queries.
- Documented public interfaces.

## 11.4 Dataset loading

Support loading canonical data from a local directory or packaged dataset.

The initial implementation should not require a network connection.

Network access belongs to ingestion and synchronization, not ordinary query operations.

## 11.5 Error handling

Use explicit, meaningful error types.

Errors should distinguish:

- Dataset not found.
- Dataset loading failure.
- Invalid JSON.
- Schema failure.
- Missing entity.
- Invalid query.
- Search/index failure.
- Unsupported version.
- Validation failure.

Do not panic for ordinary user-facing failures.

Avoid swallowing errors or returning misleading empty results.

---

# 12. CLI

## 12.1 Purpose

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

## 12.2 Command structure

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

## 12.3 CLI output

Support:

- Human-readable terminal output.
- JSON output.
- Compact output suitable for scripts.
- Clear error messages.
- Stable exit codes.

Output must be usable in terminal workflows and automation.

## 12.4 Shell integration

Do not implement shell completion for every shell immediately.

Design the command structure so shell completion can be added later without restructuring the CLI.

---

# 13. DATA EXPORTS

## 13.1 Purpose

Atlas must provide knowledge exports for consumers that do not use the Rust library.

## 13.2 Required formats

Initially:

- Full JSON dataset.
- Entity-specific JSON.
- Compact JSON.
- Generated Markdown reference.

## 13.3 Export requirements

- Deterministic output.
- Stable ordering.
- Valid encoding.
- Schema/version metadata.
- No accidental internal data leakage.
- Preserve entity IDs.
- Preserve relevant provenance.
- Support selective export where practical.

## 13.4 Generated artifacts

Generated files must be reproducible.

Do not manually modify generated artifacts.

The project must clearly distinguish canonical data from generated output.

---

# 14. NEOVIM INTEGRATION

## 14.1 Role

Neovim is the first major integration target.

Atlas must enable a Strudel Inspector experience inside Neovim without owning the editor interface.

## 14.2 Inspector capabilities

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

## 14.3 Integration boundary

Atlas must not implement:

- Floating windows.
- Neovim buffers.
- Keymaps.
- Cursor tracking.
- Lua UI.
- Editor state.
- Editor-specific commands.

These belong to the Neovim plugin.

## 14.4 Consumption methods

Evaluate the following options:

1. Generated local JSON dataset.
2. Atlas CLI queries.
3. Rust library integration through a compatible interface.
4. Future local service.

Start with the simplest method that meets actual integration requirements.

Do not require a local daemon.

Do not require Lua to embed Rust.

The Neovim integration must remain lightweight.

---

# 15. LSP INTEGRATION

## 15.1 Role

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

## 15.2 Integration capabilities

The LSP should eventually use Atlas for:

- Hover.
- Completion documentation.
- Signature help.
- Contextual reference lookup.
- Semantic explanations.
- Related-symbol navigation.
- Version-aware diagnostics.

Atlas must not duplicate the LSP's semantic engine.

---

# 16. TREE-SITTER, MINI-NOTATION PARSER AND FORMATTER

## 16.1 Tree-sitter

Atlas may provide syntax-related reference metadata.

It must not own or replace the Tree-sitter grammar.

Use explicit mappings between Atlas entities and Tree-sitter node types.

## 16.2 Mini-Notation parser

The dedicated Mini-Notation parser owns parsing and AST generation.

Atlas provides:

- Operator descriptions.
- Operand rules.
- Semantic information.
- Examples.
- Related syntax.
- Version information.

Do not assume that the parser's internal AST is identical to Atlas's data model.

## 16.3 Formatter

The formatter owns formatting behavior.

Atlas may be used to provide syntax documentation and metadata, but the formatter must not depend on Atlas for basic formatting decisions unless a specific requirement justifies it.

Avoid creating circular dependencies between Atlas, parser, formatter and LSP.

---

# 17. EXTERNAL INTEGRATIONS

## 17.1 Future integration targets

The architecture must accommodate:

- Other editors.
- IDEs.
- External CLI tools.
- Documentation generators.
- AI-assisted development tools.
- MCP-compatible interfaces.
- External applications.

## 17.2 Integration principles

- Consumers must not require access to canonical source files.
- Public exports must remain language-independent.
- Entity IDs must remain stable.
- Query behavior must be documented.
- Version information must be accessible.
- Provenance must be preserved where relevant.

## 17.3 MCP

MCP support is a future integration, not an initial core requirement.

If implemented later, it should expose Atlas queries rather than duplicate the knowledge model.

Do not make the core library dependent on MCP.

---

# 18. PROJECT STRUCTURE

Use a clean Rust project layout.

A proposed initial structure:

    strudel-atlas/
    |
    +-- AGENTS.md
    +-- SPEC.md
    +-- README.md
    +-- LICENSE
    +-- Cargo.toml
    +-- Cargo.lock
    |
    +-- schemas/
    |   +-- common.schema.json
    |   +-- entity.schema.json
    |   +-- function.schema.json
    |   +-- mini-notation.schema.json
    |   +-- package.schema.json
    |   +-- recipe.schema.json
    |
    +-- data/
    |   +-- manifest.json
    |   +-- functions/
    |   +-- mini-notation/
    |   +-- packages/
    |   +-- concepts/
    |   +-- synthesis/
    |   +-- effects/
    |   +-- tonal/
    |   +-- samples/
    |   +-- protocols/
    |   +-- recipes/
    |   +-- examples/
    |
    +-- sources/
    |   +-- sources.json
    |   +-- provenance/
    |
    +-- src/
    |   +-- lib.rs
    |   +-- error.rs
    |   +-- model/
    |   +-- dataset/
    |   +-- validation/
    |   +-- search/
    |   +-- relationships/
    |   +-- versioning/
    |   +-- ingestion/
    |   +-- export/
    |   +-- cli/
    |
    +-- tests/
    |   +-- unit/
    |   +-- integration/
    |   +-- fixtures/
    |   +-- dataset/
    |
    +-- docs/
    |   +-- architecture.md
    |   +-- data-model.md
    |   +-- ingestion.md
    |   +-- search.md
    |   +-- integrations.md
    |   +-- decisions/
    |
    +-- generated/
        +-- index.json
        +-- search-index.json
        +-- reference.md

This layout is a starting point.

Do not create every directory and module immediately.

Create components as they become part of the active implementation phase.

Avoid empty placeholder modules.

Avoid splitting the project into numerous crates without a demonstrated need.

---

# 19. DEVELOPMENT PHASES

Development must be progressive.

Do not attempt to complete the entire ecosystem in one implementation pass.

## PHASE 0 — Repository inspection and architecture

Objectives:

- Inspect the repository.
- Review AGENTS.md.
- Establish project conventions.
- Review the specification.
- Identify architectural decisions requiring clarification.
- Establish the Rust toolchain and project setup.
- Confirm the minimum dependency set.
- Define schemas and ID conventions.
- Create initial architecture documentation.

Deliverables:

- Architecture document.
- Data model proposal.
- Schema strategy.
- ID policy.
- Source/provenance model.
- Initial ADRs for major decisions.

Acceptance criteria:

- Architectural boundaries are clear.
- No unnecessary infrastructure has been introduced.
- The canonical knowledge format is defined.
- Entity identity is defined.
- Provenance and verification are designed.
- Future integration requirements are accommodated.

Do not begin bulk ingestion before foundational contracts are established.

## PHASE 1 — DATA MODEL AND SCHEMAS

Objectives:

- Implement canonical entity models.
- Define schema versioning.
- Implement JSON serialization/deserialization.
- Define stable IDs.
- Define relationship types.
- Define source records.
- Define verification status.
- Establish validation rules.

Deliverables:

- Rust models.
- JSON Schemas.
- Valid fixtures.
- Invalid fixtures.
- Schema tests.
- Documentation.

Acceptance criteria:

- Entity types are represented consistently.
- Required metadata is validated.
- IDs are deterministic and stable.
- Relationships are explicit.
- Provenance is supported.
- Version metadata is supported.
- JSON can be consumed independently of Rust.

## PHASE 2 — INITIAL KNOWLEDGE DATASET

Objectives:

Build the first verified canonical dataset.

Priority domains:

1. Official package catalog.
2. Core functions.
3. Pattern methods.
4. Mini-Notation.
5. Parameters.
6. Aliases.
7. Examples.
8. Concepts.

Deliverables:

- Initial canonical dataset.
- Source metadata.
- Entity relationships.
- Verification information.
- Dataset manifest.

Acceptance criteria:

- Every record validates.
- No duplicate canonical IDs.
- Relationships resolve.
- Provenance exists for sourced material.
- Unverified information is labeled.
- Initial dataset is useful for actual reference queries.

Do not pursue exhaustive coverage at the expense of accuracy.

## PHASE 3 — DATASET LOADER AND CORE LIBRARY

Objectives:

- Implement dataset loading.
- Implement public Atlas API.
- Implement entity lookup.
- Implement alias resolution.
- Implement relationship retrieval.
- Implement filtering.

Deliverables:

- Rust library.
- Dataset loader.
- Public query interface.
- Error types.
- Tests.

Acceptance criteria:

- The dataset loads locally.
- Entity lookup is deterministic.
- Missing entities are handled explicitly.
- Relationships can be retrieved.
- No network is required for queries.
- No editor-specific dependencies exist.

## PHASE 4 — SEARCH ENGINE

Objectives:

- Implement search and indexing.
- Add exact and alias lookup.
- Add prefix search.
- Add fuzzy search.
- Add filters.
- Add symbolic Mini-Notation search.
- Establish deterministic ranking.

Deliverables:

- Search API.
- Search index, if required.
- Search tests.
- Benchmarks using actual dataset sizes.

Acceptance criteria:

- Exact matches rank correctly.
- Aliases resolve correctly.
- Symbolic searches work.
- Filters operate correctly.
- Ranking is deterministic.
- Search results include useful metadata.
- Performance is measured.

Do not introduce semantic embeddings in this phase.

## PHASE 5 — CLI

Objectives:

Implement the standalone Atlas CLI.

Prioritize:

- Search.
- Entity inspection.
- Mini-Notation lookup.
- Package lookup.
- Related entities.
- Dataset statistics.
- Validation.
- Export.

Deliverables:

- CLI binary.
- Help output.
- Human-readable formatting.
- JSON output.
- Exit codes.
- CLI tests.

Acceptance criteria:

- The CLI can operate offline.
- Queries use the library.
- Output is useful in terminal workflows.
- JSON output is machine-readable.
- Errors are understandable.
- CLI functionality does not duplicate the query engine.

## PHASE 6 — EXPORT AND DOCUMENTATION

Objectives:

- Implement full dataset export.
- Implement entity export.
- Implement compact JSON export.
- Generate Markdown reference.
- Establish deterministic output.

Deliverables:

- Export functionality.
- Generated artifacts.
- Export tests.
- Documentation.

Acceptance criteria:

- Output is valid.
- Output is reproducible.
- Entity IDs are preserved.
- Provenance is preserved where applicable.
- Generated artifacts are clearly distinguished from canonical data.

## PHASE 7 — NEOVIM INTEGRATION

Objectives:

Integrate Atlas into the existing Strudel Neovim tooling.

Prioritize:

- Inspector lookup.
- Cursor-aware symbol lookup.
- Documentation.
- Mini-Notation inspection.
- Search.
- Related entity navigation.
- Examples.
- Package information.

Deliverables:

- Integration contract.
- Data consumption mechanism.
- Inspector reference features.
- Tests.

Acceptance criteria:

- Neovim consumes Atlas without maintaining its own reference database.
- Queries remain responsive.
- Basic inspection works offline.
- Integration remains lightweight.
- Atlas does not depend on Neovim.

## PHASE 8 — LSP INTEGRATION

Objectives:

- Integrate Atlas with the Strudel LSP.
- Provide documentation metadata.
- Support contextual lookup.
- Improve hover and completion documentation.
- Enable related-reference retrieval.

Deliverables:

- LSP integration contract.
- Atlas query adapter.
- Hover/reference integration.
- Tests.

Acceptance criteria:

- LSP consumes Atlas.
- No duplicate canonical reference data exists in the LSP.
- LSP context remains owned by the LSP.
- Atlas remains editor-independent.

## PHASE 9 — ECOSYSTEM EXPANSION

Expand the dataset progressively.

Domains:

- Synthesis.
- Audio effects.
- Samples and sample banks.
- Tonal.
- Xenharmonic.
- MIDI.
- OSC.
- Web Audio.
- Soundfonts.
- Csound.
- Serial.
- Embedding.
- External packages.
- Advanced concepts.
- Recipes and workflows.

Acceptance criteria:

- Each domain has defined scope.
- Data conforms to schemas.
- Sources are preserved.
- Relationships are meaningful.
- Coverage can be measured.
- Data is verified appropriately.

## PHASE 10 — AUTOMATED UPSTREAM MAINTENANCE

Objectives:

- Monitor upstream changes.
- Detect documentation changes.
- Detect package changes.
- Detect export changes.
- Detect removed or deprecated entities.
- Compare versioned datasets.
- Generate change reports.

Deliverables:

- Source monitoring.
- Change detection.
- Update proposals.
- Validation workflow.
- CI integration.

Acceptance criteria:

- Changes can be detected reproducibly.
- Canonical data is not overwritten blindly.
- Conflicts are reported.
- Updates can be reviewed.
- Dataset integrity is preserved.

## PHASE 11 — EXTERNAL INTEGRATIONS

Explore additional integrations only when justified.

Potential integrations:

- Other editors.
- IDEs.
- Documentation tooling.
- AI coding assistants.
- MCP.
- Local reference services.

Do not implement these integrations simply because they appear on the roadmap.

---

# 20. TESTING STRATEGY

## 20.1 Unit tests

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

## 20.2 Dataset tests

Test the complete canonical dataset:

- Schema compliance.
- Unique IDs.
- Relationship integrity.
- Duplicate detection.
- Alias conflicts.
- Source integrity.
- Version consistency.

## 20.3 Integration tests

Test:

- Dataset loading.
- Query operations.
- Search.
- CLI operations.
- Export.
- Consumer integration boundaries.

## 20.4 Regression tests

Add tests for discovered bugs.

Do not remove regression tests without a documented reason.

## 20.5 Performance tests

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

## 20.6 Test reporting

Never claim tests pass without running them.

Report:

- Tests executed.
- Tests passed.
- Tests failed.
- Tests skipped.
- Limitations.
- Performance measurements, when applicable.

---

# 21. QUALITY, SECURITY AND ERROR HANDLING

## 21.1 General

- Validate all external data.
- Treat upstream content as untrusted.
- Avoid unnecessary filesystem permissions.
- Avoid executing knowledge content.
- Do not introduce hidden network operations.
- Do not silently ignore failures.
- Do not use panic for ordinary errors.
- Use explicit error types.
- Preserve error context.

## 21.2 Dataset safety

Atlas datasets are reference data.

They must never be treated as executable code.

Examples and snippets may be displayed, exported or searched, but must not be executed by the Atlas core.

## 21.3 Filesystem behavior

- Avoid destructive operations.
- Never overwrite canonical data without an explicit, validated operation.
- Keep generated output separate from canonical data.
- Report file operation failures.
- Avoid assumptions about the current working directory.

## 21.4 Network behavior

Network access is limited to explicit source retrieval, ingestion or synchronization operations.

Normal reference queries must remain offline-capable.

---

# 22. DOCUMENTATION REQUIREMENTS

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

---

# 23. ARCHITECTURAL DECISIONS

Use ADRs for meaningful architectural choices.

Examples of decisions worth documenting:

- Canonical JSON structure.
- Schema versioning.
- Entity ID policy.
- Dataset organization.
- Search ranking.
- Fuzzy search implementation.
- Dataset packaging.
- Export contracts.
- Version compatibility representation.
- Ingestion strategy.
- Consumer integration mechanisms.

ADRs must contain:

- Context.
- Decision.
- Alternatives.
- Rationale.
- Consequences.

Do not create ADRs for trivial implementation choices.

---

# 24. AGENT WORKFLOW AND PERMISSIONS

All development agents must follow the project AGENTS.md.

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

## Approval requirements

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

---

# 25. DEFINITION OF DONE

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

---

# 26. FINAL PROJECT PRINCIPLE

Strudel Atlas must be a dependable, independent knowledge foundation for the Strudel ecosystem.

Build the knowledge model before the interfaces.

Build the query engine before consumer-specific implementations.

Preserve correctness over completeness.

Preserve simplicity over architectural fashion.

Preserve source provenance and version context.

Never allow integrations to create competing definitions of Strudel knowledge.

**The goal is not merely to document Strudel. The goal is to create structured, reusable, verifiable Strudel knowledge that can power an entire ecosystem of tools.**

