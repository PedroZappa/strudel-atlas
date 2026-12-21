# Version-aware knowledge

## Version model

The reference must be designed for version-aware queries from the beginning.

Support:

- Strudel release/version.
- Package version.
- Entity introduction.
- Entity deprecation.
- Entity removal.
- Signature changes.
- Behavior changes.
- Version-specific examples.
- Compatibility information.

Do not assume the Strudel ecosystem uses a single version number for all packages.

Resolved decision: version values are opaque strings in the schema; semver parsing is optional and used only when comparison queries need ordering. See [ADR-0003](decisions/0003-version-string-representation.md).

### Implemented version metadata

`EntityCommon` carries an opaque `version: Option<String>` plus an embedded `VersionMetadata` value. `VersionMetadata` stores opaque `introduced_in`, `deprecated_in` and `removed_in` strings, plus vectors of signature changes, behavior changes, compatibility information and version-specific examples. Missing version metadata defaults to an empty value, so unknown versions remain representable without fabricated data.

## Unknown versions

Version information must be allowed to be unknown.

Do not infer version introduction or removal from the first time a function is encountered in scraped documentation.

## Version query behavior

The query API must eventually support requests such as:

- Is this function available in version X?
- What changed between versions X and Y?
- Which functions were deprecated?
- Which functions were removed?
- What signature is valid in a specific version?
- Which examples are compatible with a specific version?

Version-aware functionality may be progressively implemented, but the schema must not require a redesign to support it.
