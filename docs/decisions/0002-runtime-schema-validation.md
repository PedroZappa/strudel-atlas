# ADR-0002: Runtime schema validation

- Status: Accepted
- Date: 2026-11-30

## Context

The specification requires both typed Rust models and versioned JSON Schemas. The project prefers a small dependency set. Runtime JSON Schema validation would add a dependency and duplicate validation already expressed by Serde types.

## Decision

Use Serde typed deserialization as runtime validation. Publish versioned JSON Schema files as external contracts and use them for CI and external-consumer validation. Do not add a runtime `jsonschema` dependency.

## Alternatives

- Validate every load with a runtime JSON Schema library: stronger contract enforcement, but extra dependency and duplicated rules.
- Use JSON Schema only with untyped maps: language-independent, but weak Rust API and poor error context.

## Rationale

Serde provides explicit errors and a typed in-memory model. JSON Schema remains valuable for consumers that do not use Rust, but it need not be executed on every ordinary query load.

## Consequences

- Runtime validation and schema validation can diverge; CI must validate fixtures and canonical data against the schemas.
- Schema changes must be deliberate and tested against existing data.
- A runtime schema validator may be adopted later only with a new ADR and dependency approval.
