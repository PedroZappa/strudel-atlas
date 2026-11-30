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

Prefer original descriptions and metadata where feasible.
