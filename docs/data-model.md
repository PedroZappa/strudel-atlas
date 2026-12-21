# Canonical knowledge model

## General entity model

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

### Implemented common metadata contract

Phase 1 implements a reusable `EntityCommon` Rust type for the required common fields. Domain-specific entities flatten it into top-level canonical JSON fields rather than nesting a `common` object.

Unknown scalar metadata is represented explicitly with JSON `null`; missing common fields are rejected during deserialization. Empty arrays are used only when a collection is genuinely empty. Records that reproduce upstream prose or examples carry an optional `attribution` string naming the source, URL and license in addition to their `sources` references.

`entity_type`, `verification`, source types and relationship types use strict snake_case Rust enums. Unknown enum values are rejected. `SourceRef` values point to full `SourceRecord` entries in the source catalog; relationship references remain intentionally minimal; the validation engine resolves them without duplicating relationship metadata. `VersionMetadata` is embedded in `EntityCommon` and uses opaque version strings for introduction, deprecation, removal, signature changes, behavior changes, compatibility and version-specific examples.

### JSON Schemas

Versioned JSON Schemas are published under `schemas/` using JSON Schema 2020-12. Schema `$id` values use the `/v1/` path, and canonical records use `schema_version` `"1"`. `common.schema.json` defines shared metadata and reusable definitions; `entity.schema.json` is the generic entity contract, while `function.schema.json`, `mini-notation.schema.json`, `package.schema.json` and `recipe.schema.json` compose the common definition with domain-specific fields through `allOf`.

### Implemented domain-specific record set

Phase 1 implements separate typed records for major domains:

- `FunctionEntity` and `MethodEntity`, sharing `FunctionDetails`.
- `MiniNotationEntity`, including explicit parser-node mappings.
- `PackageEntity`.
- `AudioEntity`.
- `MusicTheoryEntity`.
- `RecipeEntity`.
- `ExampleEntity`.
- `BasicEntity` for simple remaining kinds that do not need domain-specific fields.

These records flatten `EntityCommon` into top-level canonical JSON fields. The `Entity` union selects a variant from `entity_type` and is used by the dataset loader and public API. Domain fields use optional values where upstream information may be unknown; validation of domain/entity-type consistency is planned for later Phase 1 items.

Declared `entity_type` values without a dedicated variant (for example `recipe`, `syntax_construct` or `workflow`) load as `Entity::Generic(GenericEntity)`. Shared metadata is parsed and validated; the full original record, including unknown domain fields, is preserved verbatim and re-emitted on serialization. Undeclared type strings are still rejected. The generic fallback keeps a dataset loadable as its model grows, but it does not enforce domain-specific schemas — use the versioned JSON Schema files for that.

### Implemented source references

`SourceRef` contains only `source_id`. Full source metadata is represented by `SourceRecord` in the planned source catalog:

- `source_id`: validated lowercase dot-separated `SourceId`.
- `name`: source name.
- `url`: nullable source URL.
- `source_type`: strict `SourceType` enum.
- `publisher_or_project`: nullable publisher or project.
- `upstream_package`: nullable upstream package.
- `upstream_version`: nullable opaque upstream version.
- `retrieval`: nullable `RetrievalInfo` with `retrieved_at` and `method`.
- `license`: nullable license identifier or text.
- `attribution`: nullable attribution text.
- `schema_version`: schema version string.

`SourceRef` rejects unknown fields, so stale inline `source_type` or `url` values cannot be silently ignored.

### Implemented relationship references

`RelationshipRef` contains:

- `relation`: strict `RelationshipType` enum.
- `target`: validated canonical entity ID string.

The accepted cycle policy is available through `RelationshipType::allows_cycles()`: `true` for `related_to`, `uses` and `requires`; `false` for all other relationship types. Graph-level cycle validation is implemented in `validation::validate_dataset`; contradictory replacement checks remain future work.

### Implemented version metadata

`EntityCommon.version` is an opaque nullable string. `VersionMetadata` is embedded and defaults to an empty value. It contains:

- `introduced_in`: nullable opaque version string.
- `deprecated_in`: nullable opaque version string.
- `removed_in`: nullable opaque version string.
- `signature_changes`: list of `SignatureChange` records with `version`, `signature` and `description`.
- `behavior_changes`: list of `BehaviorChange` records with `version` and `description`.
- `compatibility`: list of `CompatibilityInfo` records with `version` and `description`.
- `examples`: list of `Example` records.

Opaque version strings are never normalized or inferred.

### Implemented function and method records

`FunctionEntity` and `MethodEntity` share `FunctionDetails`:

- `invocation`: required `InvocationKind`.
- `signature`: nullable signature string.
- `parameters`: list of `Parameter`.
- `returns`: nullable return description.
- `constraints`: list of constraint strings.
- `examples`: list of `Example`.

`Parameter` contains `name`, `parameter_type`, `description`, `required`, `default`, `pattern_compatible`, `units` and `examples`.

### Implemented Mini-Notation records

`MiniNotationEntity` contains:

- `symbol`: required syntax symbol.
- `semantics`: nullable semantics text.
- `operand_rules`: list of operand rules.
- `constraints`: list of constraints.
- `nesting_rules`: nullable nesting rules.
- `precedence`: nullable non-negative integer.
- `associativity`: nullable `Associativity` (`left`, `right`, `non_associative`).
- `parser_mappings`: list of `{ parser, node_type }`.
- `ast_mapping`: nullable AST mapping.
- `examples`: list of `Example`.

### Implemented package records

`PackageEntity` contains:

- `package_id`: package identifier.
- `responsibility`: nullable responsibility text.
- `repository`: nullable repository URL.
- `dependencies`: list of dependency identifiers.
- `exports`: list of exported names.
- `documentation`: list of documentation links.
- `maintenance_status`: nullable `MaintenanceStatus` (`active`, `maintained`, `deprecated`, `unknown`).

### Implemented audio, music theory and basic records

`AudioEntity`, `MusicTheoryEntity` and `BasicEntity` flatten `EntityCommon` and add nullable domain fields, lists and examples. `RecipeEntity` and `ExampleEntity` flatten `EntityCommon` and require their code fields.

## Entity types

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

## Stable identifiers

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

The exact identifier policy is documented in [ADR-0010](decisions/0010-entity-identifier-policy.md) and enforced by the model.

### Implemented identifier policy

Canonical IDs are lowercase, dot-separated ASCII identifiers. Each segment starts with a lowercase letter and may contain lowercase letters, digits and internal hyphens. Leading, trailing and consecutive dots and hyphens are rejected. Every ID must contain at least two segments: an entity-type-compatible prefix followed by a local name.

Representative prefixes are `function`, `method`, `operator.mini`, `construct.mini`, `package`, `effect`, `concept`, `recipe` and `sample.bank`; the complete mapping is in ADR-0010. For example, `function.jux` is valid for a function, `operator.mini.euclidean` for a Mini-Notation operator, and `recipe.generative-bassline` for a recipe. `function.jux` is rejected for a method because its prefix conflicts with the declared entity type.

The `EntityId` type validates ID syntax and serializes as a plain JSON string. `EntityCommon` deserialization validates the relationship between the ID prefix and `entity_type`. Dataset-wide ID uniqueness is checked by `validation::validate_dataset`.

Requirements:

- IDs must be unique.
- IDs must not depend on array position.
- IDs must not be generated randomly.
- Display-name changes must not automatically change IDs.
- Aliases must not create duplicate canonical entities.
- IDs must not collide across domains.
- Renames must preserve identity where possible.

## Function and method records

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

## Parameters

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

## Mini-Notation records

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

## Package records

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

## Audio and synthesis entities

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

## Music theory entities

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

## Recipe and example records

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
