# ADR-0007: Specification source of truth

- Status: Accepted
- Date: 2026-11-30

## Context

`AGENTS.md` contains the complete implementation specification and agent policy. The proposed project structure also mentioned a `SPEC.md`. Duplicating the specification would create two sources of truth.

## Decision

Keep `AGENTS.md` unchanged as the authoritative specification. Do not create `SPEC.md` unless explicitly requested. Maintain topic documents under `docs/` as an additive human-readable split.

## Alternatives

- Create `SPEC.md` and reduce `AGENTS.md` to agent policy: familiar naming, but extra churn and possible drift.
- Replace `AGENTS.md` with a pointer to `docs/`: cleaner layout, but changes authoritative agent instructions.

## Rationale

A single source of truth avoids drift. The topic split improves readability without changing authority.

## Consequences

- If `AGENTS.md` changes, corresponding topic documents must be updated.
- `docs/README.md` must state that `AGENTS.md` governs conflicts.
- Any future `SPEC.md` requires explicit approval and a migration decision.
