# Automated upstream maintenance

## Intended workflow

1. Monitor upstream Strudel docs/source for changes.
2. Detect documentation, package, export and entity changes.
3. Compare versioned datasets.
4. Generate change reports and update proposals.
5. Never overwrite canonical data blindly; require review.

## Implemented change detection

`maintenance::compare_datasets(old_dir, new_dir)` compares two dataset directories and reports added, removed and modified entity IDs. Modification is determined by comparing canonical JSON values, so formatting-only differences are ignored. `render_report` produces a human-readable summary.

Upstream source monitoring and automatic update proposals remain deferred.

## Pinned source drift cadence (A-15, decided 2026-12-29)

The operator approved a **monthly read-only drift check** of the pinned
upstream inputs:

- `sources/strudel-docs-current.json` and `sources/strudel-guides-current.json`
  against the current `https://strudel.cc/` REPL documentation and official
  guide pages.
- `sources/sources.json` pinned package versions and the
  `https://codeberg.org/uzu/strudel` upstream repository for changed exports
  or removed names.

Each check writes a change report using `maintenance::compare_datasets` or an
equivalent read-only diff; it never overwrites canonical `data/` or `sources/`
files. The operator decides whether to accept, defer or reject any proposed
update, and each accepted update goes through the normal ingestion, validation
(`atlas validate`) and release gates. Automated monitoring and automatic update
proposals stay deferred.
