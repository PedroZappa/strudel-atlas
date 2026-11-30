# Quality, security and error handling

## General

- Validate all external data.
- Treat upstream content as untrusted.
- Avoid unnecessary filesystem permissions.
- Avoid executing knowledge content.
- Do not introduce hidden network operations.
- Do not silently ignore failures.
- Do not use panic for ordinary errors.
- Use explicit error types.
- Preserve error context.

## Dataset safety

Atlas datasets are reference data.

They must never be treated as executable code.

Examples and snippets may be displayed, exported or searched, but must not be executed by the Atlas core.

## Filesystem behavior

- Avoid destructive operations.
- Never overwrite canonical data without an explicit, validated operation.
- Keep generated output separate from canonical data.
- Report file operation failures.
- Avoid assumptions about the current working directory.

## Network behavior

Network access is limited to explicit source retrieval, ingestion or synchronization operations.

Normal reference queries must remain offline-capable.
