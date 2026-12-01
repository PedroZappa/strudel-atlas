# 0010 — Entity identifier policy

- Status: Accepted
- Date: 2026-12-01

## Context

Strudel Atlas needs stable canonical identifiers that are unique across domains and independent of display names. The specification gives examples such as `function.jux`, `operator.mini.euclidean`, `package.core`, `effect.delay`, `concept.pattern` and `recipe.generative-bassline`, but does not define an exact enforceable grammar. Phase 1 must make the policy explicit before canonical datasets are created.

## Decision

Canonical entity IDs use strict namespaced identifiers.

Grammar:

- Lowercase ASCII letters, ASCII digits and internal hyphens are allowed inside segments.
- Each segment must start with a lowercase ASCII letter.
- Hyphens must not lead, trail or repeat inside a segment.
- Segments are separated by single dots; leading, trailing and consecutive dots are rejected.
- An ID must contain at least two segments.
- The ID must begin with the prefix required by its `entity_type`, followed by at least one local segment.

Required prefixes:

| Entity type | ID prefix |
| --- | --- |
| Function | `function` |
| Method | `method` |
| Syntax construct | `syntax` |
| Operator | `operator` |
| Parameter | `parameter` |
| Type | `type` |
| Expression | `expression` |
| Language feature | `language` |
| Mini-Notation operator | `operator.mini` |
| Mini-Notation construct | `construct.mini` |
| Pattern operation | `pattern.operation` |
| Pattern transformation | `pattern.transformation` |
| Timing construct | `timing` |
| Conditional construct | `conditional` |
| Package | `package` |
| Module | `module` |
| Integration | `integration` |
| Protocol | `protocol` |
| Output backend | `backend` |
| Synthesizer | `synth` |
| Oscillator | `oscillator` |
| Instrument | `instrument` |
| Sample | `sample` |
| Sample bank | `sample.bank` |
| Effect | `effect` |
| Filter | `filter` |
| Envelope | `envelope` |
| Modulator | `modulator` |
| Note | `note` |
| Scale | `scale` |
| Chord | `chord` |
| Interval | `interval` |
| Voicing | `voicing` |
| Tuning system | `tuning` |
| Concept | `concept` |
| Technique | `technique` |
| Recipe | `recipe` |
| Example | `example` |
| Tutorial | `tutorial` |
| Workflow | `workflow` |

Syntax is enforced by a validated `EntityId` type. `EntityCommon` deserialization additionally rejects an ID whose prefix conflicts with its declared `entity_type`. Dataset-level uniqueness is validated later when the canonical dataset loader is implemented.

## Alternatives

1. **Structural-only validation.** Require safe dot-separated segments without checking a domain prefix. This is permissive but cannot prevent cross-domain collisions or classify records reliably by ID.
2. **Exact `entity_type` prefix.** Derive the prefix mechanically from the serialized entity type. This is simple but conflicts with established examples such as `operator.mini.euclidean` and would expose implementation-oriented names such as `mini_notation_operator`.
3. **Free-form opaque IDs.** Allow arbitrary strings. This maximizes flexibility but provides no guarantees about stability, portability or safe use in filenames, URLs and tooling.

## Rationale

The namespaced grammar preserves the documented conventions while making them enforceable. A compact prefix table gives Mini-Notation and audio domains explicit namespaces without collapsing them into generic functions. Requiring lowercase ASCII segments avoids case-sensitive collisions and problematic characters in paths, exports and queries. Separating syntax validation from entity-type compatibility keeps errors specific and reportable.

## Consequences

- New entity types need an explicit prefix before they can be used in canonical records.
- Existing upstream names containing uppercase characters, underscores or symbols must be normalized into IDs; the original name belongs in `name`, `aliases` or `symbol`.
- IDs cannot be inferred automatically from display names or array positions.
- Invalid IDs are rejected during deserialization and cannot enter through ordinary typed constructors.
- Direct Rust construction of `EntityCommon` can bypass the cross-field prefix check until a full validation API is added; canonical JSON loading cannot.
- Dataset validation must still enforce uniqueness across all records.
