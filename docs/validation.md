# Validation engine

## Responsibilities

The validation engine must verify canonical knowledge before publication.

Entity IDs are already validated during canonical model deserialization: syntax is enforced by `EntityId`, and `EntityCommon` checks that the ID prefix is compatible with `entity_type`. Dataset-level checks such as ID uniqueness are implemented with the dataset validation engine.

## Schema validation

Validate:

- Entity structure.
- Required fields.
- Types.
- Enumerated values.
- Version metadata.
- Source metadata.
- Relationship structure.
- Domain-specific constraints.

## Dataset validation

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

## Validation reporting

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

## Validation modes

Support:

- Single-record validation.
- Dataset validation.
- Schema validation.
- Relationship validation.
- Full validation.
- CI validation.

## Implemented validation

`validation::validate_dataset(&Atlas)` and `atlas validate` check schema versions, duplicate IDs loaded from disk, duplicate and colliding aliases, unknown sources, unknown package owners, duplicate relationships, missing relationship targets, self-references and cycles for relationship types that prohibit cycles. Results are a `ValidationReport` with counts, errors and warnings, available in human, JSON and compact output. Errors produce a non-zero CLI exit code.

Upstream synonyms shared by a global function and a pattern method of the same name are reported as warnings rather than errors, because they are distinct canonical entities with an intentional shared alias. Three such aliases currently exist in the canonical dataset: `density` (`function.fast` and `method.fast`), `seg` (`function.segment` and `method.segment`), and `sparsity` (`function.slow` and `method.slow`). They are expected upstream behavior, not corrupt data; the warnings stay visible so consumers can see that alias resolution may be ambiguous. `resolve_alias` still returns the first match in canonical ID order.
