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
