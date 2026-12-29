//! Normalized editor-reference export from the pinned live documentation array.
//!
//! Atlas owns the canonical conversion of upstream JSDoc HTML into bounded
//! plain text while preserving paragraphs, list lines and Strudel code syntax.
//! Consumers such as `strdl.nvim` read `generated/live-docs-normalized.json`
//! instead of shipping a second HTML normalizer or a second copy of the docs.

use std::fs;
use std::path::Path;

use serde_json::{Value, json, to_string_pretty};
use thiserror::Error;

const ALLOWED_PACKAGES: &[&str] = &[
    "core",
    "pattern",
    "tonal",
    "webaudio",
    "superdough",
    "draw",
    "xen",
    "mini",
    "edo",
    "websocket",
];
const EXCLUDED_TAGS: &[&str] = &["noautocomplete", "superdirtonly"];
const MAX_NAME: usize = 64;
const MAX_LONGNAME: usize = 64;
const MAX_PARAM_NAME: usize = 32;
const MAX_SYNONYM: usize = 32;
const MAX_TAG: usize = 32;
const MAX_TYPE: usize = 80;
const MAX_PARAMS: usize = 8;
const MAX_EXAMPLES: usize = 4;
const MAX_SYNONYMS: usize = 8;
const MAX_TAGS: usize = 6;
const MAX_RETURNS: usize = 2;
const MAX_TEXT: usize = 600;

const PARAGRAPH: char = '\u{1}';
const LINE: char = '\u{2}';

/// Failures while exporting normalized live documentation.
#[derive(Debug, Error)]
pub enum LiveDocsExportError {
    /// The pinned documentation file could not be read.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    /// The pinned documentation file is not valid JSON.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// The root JSON value is not an array of documentation entries.
    #[error("live docs input must be a JSON array")]
    NotAnArray,
}

/// Map a live-docs filename to its editor-reference display category.
fn category(filename: &str, package: &str) -> &'static str {
    match filename {
        "controls.mjs" => "Controls",
        "signal.mjs" | "atoms.mjs" => "Signal",
        "tonal.mjs" | "voicings.mjs" | "tune.mjs" | "xen.mjs" => "Tonal",
        "webaudio.mjs" | "worklets.mjs" | "reverbGen.mjs" | "ola-processor.js" => "Web Audio",
        "superdough.mjs" | "sampler.mjs" | "wavetable.mjs" => "Samples",
        "pianoroll.mjs" | "pitchwheel.mjs" | "spiral.mjs" => "Visual",
        _ => match package {
            "tonal" => "Tonal",
            "webaudio" => "Web Audio",
            "superdough" => "Samples",
            _ => "Pattern",
        },
    }
}

/// Extract the Strudel package segment from a live-docs `meta.path`.
fn package_of(entry: &Value) -> &str {
    let Some(path) = entry
        .get("meta")
        .and_then(|m| m.get("path"))
        .and_then(Value::as_str)
    else {
        return "";
    };
    let mut parts = path.split('/');
    let mut package = "";
    while let Some(part) = parts.next() {
        if part == "packages" {
            package = parts.next().unwrap_or("");
            break;
        }
    }
    package
}

/// Convert upstream HTML prose into bounded plain text with structure intact.
///
/// Closing block tags become blank-line paragraph breaks; `<br>`, list items
/// and closing list tags become hard line breaks; source soft wraps become
/// spaces; inline tags disappear without adding spaces; common HTML entities
/// are decoded. Text is bounded after conversion so tag-heavy prose is never
/// cut in the middle of a tag.
fn plain_html(value: Option<&str>) -> String {
    let Some(raw) = value else {
        return String::new();
    };
    let expanded = raw.replace("\\n", "\n");
    let mut normalized = String::with_capacity(expanded.len());
    let mut chars = expanded.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '<' {
            let mut tag = String::new();
            let mut closed = false;
            for next in chars.by_ref() {
                if next == '>' {
                    closed = true;
                    break;
                }
                tag.push(next);
            }
            if closed {
                let lower = tag.to_ascii_lowercase();
                let trimmed = lower.trim_start_matches('/').trim();
                let name = trimmed
                    .split(|c: char| c.is_ascii_whitespace() || c == '/')
                    .next()
                    .unwrap_or("");
                let closing = lower.trim_start().starts_with('/');
                let replacement = match (closing, name) {
                    (false, "br") => Some(LINE),
                    (
                        true,
                        "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote"
                        | "pre",
                    ) => Some(PARAGRAPH),
                    (true, "ul" | "ol") => Some(LINE),
                    (false, "li") => Some(LINE),
                    _ => None,
                };
                if let Some(sentinel) = replacement {
                    normalized.push(sentinel);
                }
                continue;
            }
            normalized.push('<');
        }
        if character == '&' {
            let mut entity = String::new();
            while let Some(&next) = chars.peek() {
                if next == ';' || entity.len() >= 12 {
                    break;
                }
                entity.push(chars.next().unwrap_or(next));
            }
            if chars.peek() == Some(&';') {
                chars.next();
            }
            let lower = entity.to_ascii_lowercase();
            let decoded = match lower.as_str() {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" | "#39" | "#x27" => Some('\''),
                "nbsp" => Some(' '),
                "amp" => Some('&'),
                _ => None,
            };
            if let Some(decoded) = decoded {
                normalized.push(decoded);
            } else {
                normalized.push('&');
                normalized.push_str(&entity);
                normalized.push(';');
            }
        } else {
            normalized.push(character);
        }
    }

    let mut collapsed = String::with_capacity(normalized.len());
    let mut in_whitespace = false;
    for character in normalized.chars() {
        if character == '\r' || character == '\n' || character == ' ' || character == '\t' {
            if !in_whitespace {
                collapsed.push(' ');
                in_whitespace = true;
            }
        } else {
            collapsed.push(character);
            in_whitespace = false;
        }
    }

    let mut lines = Vec::new();
    for block in collapsed.split(PARAGRAPH) {
        let block_lines: Vec<String> = block
            .split(LINE)
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        if !block_lines.is_empty() {
            lines.extend(block_lines);
            lines.push(String::new());
        }
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines.join("\n").chars().take(MAX_TEXT).collect()
}

/// Normalize a Strudel code example without stripping pattern syntax.
fn code_text(value: Option<&str>) -> String {
    value
        .unwrap_or("")
        .replace("\\n", "\n")
        .trim()
        .chars()
        .take(MAX_TEXT)
        .collect()
}

/// Collect lower-cased tag names from a live-docs entry.
fn tag_names(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|tags| {
            tags.iter()
                .map(|tag| {
                    tag.as_str()
                        .or_else(|| tag.get("title").and_then(Value::as_str))
                        .unwrap_or("")
                        .to_ascii_lowercase()
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Render a live-docs type descriptor into a compact union string.
fn type_names(value: Option<&Value>) -> String {
    value
        .and_then(|type_value| type_value.get("names"))
        .and_then(Value::as_array)
        .map(|names| {
            names
                .iter()
                .filter_map(Value::as_str)
                .filter(|name| !name.is_empty())
                .take(4)
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .unwrap_or_default()
}

/// Build one normalized reference entry from a pinned live-docs record.
fn normalize_entry(entry: &Value) -> Option<Value> {
    let package = package_of(entry);
    if !ALLOWED_PACKAGES.contains(&package) {
        return None;
    }
    let tags = tag_names(entry.get("tags"));
    if tags.iter().any(|tag| EXCLUDED_TAGS.contains(&tag.as_str())) {
        return None;
    }
    let name = entry.get("name").and_then(Value::as_str).unwrap_or("");
    if name.is_empty() || name.chars().count() > MAX_NAME {
        return None;
    }
    let filename = entry
        .get("meta")
        .and_then(|m| m.get("filename"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let params = entry
        .get("params")
        .and_then(Value::as_array)
        .map(|params| {
            params
                .iter()
                .take(MAX_PARAMS)
                .map(|param| {
                    json!({
                        "name": param.get("name").and_then(Value::as_str).unwrap_or("")
                            .chars().take(MAX_PARAM_NAME).collect::<String>(),
                        "type": type_names(param.get("type"))
                            .chars().take(MAX_TYPE).collect::<String>(),
                        "description": plain_html(param.get("description").and_then(Value::as_str)),
                    })
                })
                .filter(|param| !param["name"].as_str().unwrap_or("").is_empty())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let examples = entry
        .get("examples")
        .and_then(Value::as_array)
        .map(|examples| {
            examples
                .iter()
                .take(MAX_EXAMPLES)
                .map(|example| {
                    code_text(
                        example
                            .as_str()
                            .or_else(|| example.get("code").and_then(Value::as_str)),
                    )
                })
                .filter(|example| !example.is_empty())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let synonyms = entry
        .get("synonyms")
        .and_then(Value::as_array)
        .map(|synonyms| {
            synonyms
                .iter()
                .filter_map(Value::as_str)
                .filter(|value| !value.is_empty())
                .take(MAX_SYNONYMS)
                .map(|value| value.chars().take(MAX_SYNONYM).collect::<String>())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let filtered_tags = tags
        .into_iter()
        .filter(|tag| !tag.is_empty() && !EXCLUDED_TAGS.contains(&tag.as_str()))
        .take(MAX_TAGS)
        .map(|tag| tag.chars().take(MAX_TAG).collect::<String>())
        .collect::<Vec<_>>();

    let returns = entry
        .get("returns")
        .and_then(Value::as_array)
        .map(|returns| {
            returns
                .iter()
                .take(MAX_RETURNS)
                .map(|item| {
                    type_names(item.get("type"))
                        .chars()
                        .take(MAX_TYPE)
                        .collect::<String>()
                })
                .filter(|item| !item.is_empty())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let longname = entry
        .get("longname")
        .and_then(Value::as_str)
        .unwrap_or(name)
        .chars()
        .take(MAX_LONGNAME)
        .collect::<String>();

    Some(json!({
        "name": name,
        "longname": longname,
        "description": plain_html(entry.get("description").and_then(Value::as_str)),
        "params": params,
        "examples": examples,
        "synonyms": synonyms,
        "tags": filtered_tags,
        "returns": returns,
        "source": format!("{package}/{}", filename.chars().take(64).collect::<String>()),
        "category": category(filename, package),
    }))
}

/// Export normalized editor-reference entries from a pinned live-docs JSON file.
///
/// The output is a deterministic JSON array of bounded reference entries ready
/// for editor consumers; editor-specific prose overrides and curated local
/// entries are applied by the consumer, not here.
///
/// # Errors
///
/// Returns [`LiveDocsExportError::Io`] when the source cannot be read,
/// [`LiveDocsExportError::Json`] when it is invalid JSON, or
/// [`LiveDocsExportError::NotAnArray`] when its root is not an array.
pub fn normalized_live_docs(path: &Path) -> Result<String, LiveDocsExportError> {
    let text = fs::read_to_string(path)?;
    let value: Value = serde_json::from_str(&text)?;
    let entries = value.as_array().ok_or(LiveDocsExportError::NotAnArray)?;
    let normalized: Vec<Value> = entries.iter().filter_map(normalize_entry).collect();
    Ok(to_string_pretty(&normalized)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_html_joins_soft_wraps_and_keeps_paragraphs_and_lists() {
        let html =
            "<p>Sets the Frequency Modulation of the synth.</p>\n<p>A number may be added.</p>";
        assert_eq!(
            plain_html(Some(html)),
            "Sets the Frequency Modulation of the synth.\n\nA number may be added."
        );
        let list = "<p>Choose:</p>\n<ul>\n<li><code>below</code>: low</li>\n<li><code>above</code>: high</li>\n</ul>";
        assert_eq!(plain_html(Some(list)), "Choose:\n\nbelow: low\nabove: high");
    }

    #[test]
    fn plain_html_decodes_entities_without_stripping_inline_code() {
        let html = "<p><code>c</code>, <code>bb</code> &lt;= anchor &amp; &gt;= 0</p>";
        assert_eq!(plain_html(Some(html)), "c, bb <= anchor & >= 0");
    }

    #[test]
    fn code_text_keeps_mini_notation_alternation() {
        assert_eq!(code_text(Some(".n(\"<0 1>\")")), ".n(\"<0 1>\")");
        assert_eq!(code_text(Some("a\\nb")), "a\nb");
    }

    #[test]
    fn normalize_entry_bounds_fields_and_excludes_tags() {
        let blocked = json!({"name": "hidden", "tags": ["noautocomplete"], "meta": {"path": "/packages/core/pattern.mjs"}});
        assert_eq!(normalize_entry(&blocked), None);

        let entry = json!({
            "name": "demo",
            "longname": "Pattern#demo",
            "description": "<p>First line\nsoft wrap.</p><p>Second.</p>",
            "tags": ["core"],
            "params": [{"name": "x", "type": {"names": ["number", "Pattern"]}, "description": "<p>Value</p>"}],
            "examples": [{"code": "note(\"<0 1>\")"}],
            "synonyms": ["d"],
            "returns": [{"type": {"names": ["Pattern"]}}],
            "meta": {"filename": "pattern.mjs", "path": "/packages/core/pattern.mjs"},
        });
        let normalized = normalize_entry(&entry).expect("entry is kept");
        assert_eq!(
            normalized["description"],
            "First line soft wrap.\n\nSecond."
        );
        assert_eq!(normalized["tags"], json!(["core"]));
        assert_eq!(normalized["params"][0]["type"], "number | Pattern");
        assert_eq!(normalized["examples"][0], "note(\"<0 1>\")");
        assert_eq!(normalized["category"], "Pattern");
        assert_eq!(normalized["source"], "core/pattern.mjs");
    }
}
