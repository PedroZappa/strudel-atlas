# Strudel Atlas documentation

This directory splits the authoritative specification into topic-oriented documents.

- The authoritative specification and agent policy remains [`../AGENTS.md`](../AGENTS.md), unchanged.
- These documents are the human-readable topic split of that specification.
- Where wording differs, `AGENTS.md` governs.
- The implementation status is tracked in [`roadmap.md`](roadmap.md).
- Implemented behavior is labeled as implemented in the relevant topic document; planned items remain labeled as planned.

## Index

- [Overview and principles](overview.md)
- [Architecture and project structure](architecture.md)
- [Technology requirements](technology.md)
- [Canonical knowledge model](data-model.md)
- [Relationship model](relationships.md)
- [Provenance, verification and licensing](provenance.md)
- [Version-aware knowledge](versioning.md)
- [Source ingestion](ingestion.md)
- [Validation engine](validation.md)
- [Automated upstream maintenance](maintenance.md)
- [Search and query engine](search.md)
- [Rust library API](rust-api.md)
- [CLI](cli.md)
- [Data exports](exports.md)
- [Integrations](integrations.md)
- [Testing strategy](testing.md)
- [Quality, security and error handling](quality.md)
- [Documentation, agent workflow and definition of done](workflow.md)
- [Implementation roadmap](roadmap.md)
- [Archived roadmap phases](roadmap-archive.md)
- [Architecture decision records](decisions/README.md)

Formal ADRs are in [`decisions/`](decisions/README.md). The roadmap also summarizes resolved decisions.
