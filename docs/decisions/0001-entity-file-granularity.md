# ADR-0001: Entity file granularity

- Status: Accepted
- Date: 2026-11-30

## Context

Canonical knowledge is stored as version-controlled JSON under domain directories. The project needs a file layout that supports reviewable diffs, deterministic loading and a manageable number of files as the dataset grows.

## Decision

Use one JSON file per entity under domain directories. Switch to grouped files only when a domain exceeds approximately 200 entities or tooling shows that the file count is causing a concrete problem.

## Alternatives

- One JSON array file per domain from the start: fewer files, but coarser diffs and harder review.
- One large JSON file for the entire dataset: simple loading, but poor diffability and conflict-prone.
- A database: rejected by the specification for the initial implementation.

## Rationale

One file per entity maximizes diff clarity and supports per-entity review while keeping the loader simple. A numeric threshold prevents premature grouping without ruling it out when justified.

## Consequences

- The dataset may contain many small files.
- Dataset loading must use deterministic path ordering.
- The threshold must be revisited with evidence, not applied automatically.
- Grouped files require a schema and loader change if adopted later.
