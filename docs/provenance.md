# Provenance, verification and licensing

## Source records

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

## Source types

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

## Verification status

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

### Implemented source and verification model

Source metadata is represented by a `SourceRef` containing a validated lowercase dot-separated `source_id`. Full source metadata lives in the version-controlled `sources/sources.json` catalog as `SourceRecord`, including name, URL, source type, publisher or project, upstream package, upstream version, retrieval details, license and attribution.

The catalog currently records the official generated reference, Mini-Notation and package documentation, the technical manuals, the Codeberg monorepo and pinned npm package manifests. Upstream Strudel sources are licensed `AGPL-3.0-or-later`; pin exact upstream versions when ingesting, because package versions differ across the monorepo.

Descriptions and examples were originally authored from the Strudel 1.2.5 live documentation extract; structured fields were later refreshed from `official.live-docs-current`, the pinned 2026-12-21 REPL page extract (`sources/strudel-docs-current.json`). Updated records retain both source references. Package `upstream_version` values were refreshed from the npm registry on 2026-12-21 (mostly 1.3.0/1.4.0). These version sets are deliberately distinct: a package-version refresh does not re-verify the documentation-derived entity fields. `upstream.reference` remains pinned at 1.2.2 because that is still the latest published `@strudel/reference`.

All 44 catalog sources — including the 26 pinned official website guide pages in `sources/strudel-guides-current.json` — are `AGPL-3.0-or-later` with recorded attribution, matching the crate license. Maintainer sign-off for redistribution of the 0.1.0 crates.io package was recorded on 2026-12-22 (see [ADR-0012](decisions/0012-crates-io-publication.md)); the added guide prose and examples are bounded and credited per entity for the 0.2.0 release.

`VerificationStatus` is a strict snake_case enum with the following meanings:

- `verified`: reviewed and confirmed against available authoritative evidence.
- `source_verified`: confirmed directly against upstream source code.
- `documentation_derived`: derived from official documentation without independent source verification.
- `partially_verified`: some fields are verified, while others remain unverified.
- `unverified`: no verification has been performed.
- `deprecated`: the entity is deprecated; this is a lifecycle state as well as a verification marker.
- `unknown`: verification status cannot be determined.

## Entities absent from the latest documentation extract

The 13 promoted entities sourced only from `official.live-docs` (Strudel 1.2.5)
and absent from `official.live-docs-current` were verified on 2026-12-29 against
the authoritative upstream `uzu/strudel` main tree `e1928d26` via the pinned
source `upstream.main-e1928d26`. All 13 exist upstream; none was removed, so all
are retained with `verification: source_verified` and exact file/line
attribution. Absence from a documentation extract is not evidence of removal
(`AGENTS.md` §7.2).

| Entity ID | Upstream evidence (main tree `e1928d26`) | Decision |
| --- | --- | --- |
| `function.applygraduallowpass` | `packages/superdough/reverbGen.mjs:88` (`var applyGradualLowpass`) | Retain as unexported internal helper |
| `function.euclidrot` | `packages/pattern/euclid.mjs:218` (`register(['euclidrot', 'euclidRot'], ...)`) | Retain as registered public method |
| `function.exportcheckpoint` | `packages/webaudio/webaudio.mjs:20,27` (`getExportCheckpoints`, `ExportCheckpoint` type) | Retain as internal webaudio helper/type |
| `function.getallchanneldata` | `packages/superdough/reverbGen.mjs:123` (`var getAllChannelData`) | Retain as unexported internal helper |
| `function.keydown` | `packages/pattern/signal.mjs:1095` (`export function _keyDown`) | Retain as exported underscore helper |
| `function.olaprocessor` | `packages/superdough/ola-processor.js:7` (`class OLAProcessor`) | Retain as internal worklet class |
| `function.randomsample` | `packages/superdough/reverbGen.mjs:133` (`var randomSample`) | Retain as unexported internal helper |
| `method.choose` | `packages/pattern/signal.mjs:639` (`@name choose`) | Retain as public pattern method |
| `method.cpm` | `packages/core/repl.mjs:259` (`register('cpm', ...)`) | Retain as public REPL-injected method |
| `method.fadetime` | `packages/core/controls.mjs:2314,2324` (`@name fadeTime`, `@tags superdirt`) | Retain as public upstream `superdirt` control |
| `method.octave` | `packages/core/controls.mjs:2531,2540` (`@name octave`, `@tags superdirt`) | Retain as public upstream `superdirt` control |
| `method.panspan` | `packages/core/controls.mjs:2610,2619` (`@name panspan`, `@tags superdirt`) | Retain as public upstream `superdirt` control |
| `method.pansplay` | `packages/core/controls.mjs:2623,2632` (`@name pansplay`, `@tags superdirt`) | Retain as public upstream `superdirt` control |

## Discrepancies

When official documentation and source code disagree:

- Preserve source references to both.
- Identify the discrepancy.
- Do not silently overwrite one source with another.
- Mark the record appropriately.
- Investigate the discrepancy when possible.
- Record the resolution and its rationale.

## Licensing

Atlas must preserve appropriate attribution and license metadata.

Before redistributing imported documentation or examples:

- Inspect the source license.
- Confirm redistribution rights.
- Preserve required attribution.
- Record source information.
- Avoid importing large copyrighted documentation blocks unnecessarily.

Bounded upstream prose and examples are reproduced in entity records, with an `attribution` field on each such record naming the source, URL and `AGPL-3.0-or-later` license. This satisfies the explicit-credit requirement while keeping imported text limited to what is needed for reference. Examples are displayed and searched, never executed.
