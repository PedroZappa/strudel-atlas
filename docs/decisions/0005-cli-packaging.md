# ADR-0005: CLI packaging

- Status: Accepted
- Date: 2026-11-30

## Context

The specification allows a single crate initially but warns against premature workspace complexity. The CLI is the first consumer of the library.

## Decision

Keep the CLI in the same crate as a binary target during initial development. Split it into a separate crate only when a concrete build or distribution need appears.

## Alternatives

- Separate library and CLI crates from the start: clearer distribution boundary, but more workspace complexity.
- Keep the CLI in the same crate permanently: simplest, but may become limiting if CLI dependencies dominate builds.

## Rationale

A single crate minimizes setup and dependency management while still enforcing that the CLI consumes the public library API.

## Consequences

- The CLI must not access private library internals.
- If build cost or release requirements become concrete, revisit with a new ADR before splitting.
