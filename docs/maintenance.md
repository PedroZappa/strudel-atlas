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
