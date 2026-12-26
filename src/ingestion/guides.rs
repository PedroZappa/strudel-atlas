//! Ingestion from pinned official Strudel website guide pages.
//!
//! Unlike the JSDoc live-docs extract, these pages are prose/HTML documents.
//! This module extracts bounded plain text, headings, code examples and internal
//! links from a pinned local snapshot, then produces reviewable candidate
//! entities. No network access or code execution occurs here.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;

use serde::{Deserialize, Serialize};

use crate::Atlas;
use crate::ingestion::live_docs::{IngestReport, IngestResult, IngestionError};
use crate::model::{
    BasicEntity, Complexity, Entity, EntityCommon, EntityId, EntityType, Example, RecipeEntity,
    RelationshipRef, RelationshipType, SourceId, SourceRef, VerificationStatus,
};
use crate::text::sanitize_text;

const MAX_DESCRIPTION: usize = 600;
const MAX_DETAIL: usize = 6000;
const MAX_EXAMPLES: usize = 4;
const MAX_CODE: usize = 600;
const MAX_LINKS: usize = 12;
const MAX_TEXT_BLOCK: usize = 4000;
const MIN_SECTION_PROSE: usize = 40;

/// Pinned snapshot of official Strudel website guide pages.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GuideSnapshot {
    /// Date the pages were fetched.
    pub retrieved_at: String,
    /// License of the pinned upstream pages.
    pub license: String,
    /// Attribution text for the upstream documentation.
    pub attribution: String,
    /// Pinned HTML pages.
    pub pages: Vec<GuidePage>,
}

/// One pinned HTML page from the official Strudel website.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GuidePage {
    /// Canonical `strudel.cc` page URL.
    pub url: String,
    /// Human-readable page title.
    pub title: String,
    /// Pinned page HTML.
    pub html: String,
}

#[derive(Debug, Clone)]
enum Block {
    Heading {
        level: u8,
        id: Option<String>,
        text: String,
    },
    Prose(String),
    Code(String),
    Link(String),
}

#[derive(Debug, Clone)]
struct Section {
    heading: Option<(String, String)>,
    prose: Vec<String>,
    code: Vec<String>,
    links: Vec<String>,
}

/// Read a pinned guide snapshot and produce candidate entities.
///
/// `--source-id` (for example `official.guide`) is a prefix: each page must have
/// a matching catalog entry `<prefix>.<url-path>`, such as
/// `official.guide.learn.mini-notation`. Entities already present in `atlas`, by
/// canonical ID or alias, are skipped; canonical data is never modified.
///
/// # Errors
///
/// Returns [`IngestionError::Io`] when the snapshot cannot be read,
/// [`IngestionError::Json`] when it is not valid JSON,
/// [`IngestionError::InvalidSource`] when the source prefix is invalid, and
/// [`IngestionError::ValidationFailed`] when required catalog entries are
/// missing or generated candidates collide.
pub fn ingest_guides(
    path: &std::path::Path,
    source_id: &str,
    atlas: &Atlas,
) -> Result<IngestResult, IngestionError> {
    SourceId::new(source_id).map_err(|error| IngestionError::InvalidSource(error.to_string()))?;
    let text = fs::read_to_string(path)?;
    let snapshot: GuideSnapshot = serde_json::from_str(&text)?;

    let catalog: BTreeSet<&str> = atlas
        .sources()
        .iter()
        .map(|record| record.source_id.as_str())
        .collect();
    let existing_ids: BTreeSet<String> = atlas.entities().keys().cloned().collect();
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut errors = Vec::new();

    for page in &snapshot.pages {
        let Some((segments, _)) = url_segments(&page.url) else {
            continue;
        };
        let source = format!("{source_id}.{segments}");
        if let Some(record) = atlas
            .sources()
            .iter()
            .find(|item| item.source_id.as_str() == source)
            && (record.license.as_deref() != Some(snapshot.license.as_str())
                || record.attribution.as_deref() != Some(snapshot.attribution.as_str()))
        {
            errors.push(format!("license or attribution mismatch for {source}"));
        }
    }

    let page_targets: BTreeMap<String, String> = snapshot
        .pages
        .iter()
        .filter_map(|page| {
            let (segments, _) = url_segments(&page.url)?;
            Some((
                normalize_guide_url(&page.url)?,
                entity_id("tutorial", &segments, None)?,
            ))
        })
        .collect();

    let mut report = IngestReport {
        input_entries: snapshot.pages.len(),
        ..Default::default()
    };
    let mut candidates = Vec::new();

    for page in &snapshot.pages {
        let Some((segments, area)) = url_segments(&page.url) else {
            report.skipped_unsupported += 1;
            errors.push(format!("unsupported guide URL: {}", page.url));
            continue;
        };
        let source = format!("{source_id}.{segments}");
        let Some(credit) = catalog
            .contains(source.as_str())
            .then(|| source_credit(atlas, &source))
            .flatten()
        else {
            errors.push(format!("missing catalog source: {source}"));
            continue;
        };
        let Some(blocks) = extract_blocks(&page.html) else {
            report.skipped_unsupported += 1;
            errors.push(format!("no article prose found: {}", page.url));
            continue;
        };
        let Some(page_id) = entity_id("tutorial", &segments, None) else {
            report.skipped_unsupported += 1;
            errors.push(format!("invalid guide ID for: {}", page.url));
            continue;
        };

        let (title, sections) = group_sections(blocks);
        let name = title.unwrap_or_else(|| page.title.clone());
        let page_prose = collect_prose(&sections);
        let page_code: Vec<String> = sections
            .iter()
            .flat_map(|section| section.code.iter().cloned())
            .collect();

        let mut page_relationships = Vec::new();
        let mut relation_targets = BTreeSet::new();
        for link in sections.iter().flat_map(|section| section.links.iter()) {
            let Some(normalized) = normalize_guide_url(link) else {
                continue;
            };
            if Some(normalized.as_str()) == normalize_guide_url(&page.url).as_deref() {
                continue;
            }
            if let Some(target_id) = page_targets.get(&normalized)
                && relation_targets.insert(target_id.clone())
                && relation_targets.len() <= MAX_LINKS
            {
                page_relationships.push(RelationshipRef {
                    relation: RelationshipType::RelatedTo,
                    target: target_id.clone(),
                });
            }
        }

        let mut produced = vec![Entity::Concept(BasicEntity {
            common: common_metadata(
                page_id.clone(),
                EntityType::Tutorial,
                name,
                bounded(&page_prose, MAX_DESCRIPTION),
                &source,
                credit.clone(),
                &area,
            ),
            detail: Some(bounded(&page_prose, MAX_DETAIL)),
            examples: bounded_examples(&page_code),
        })];

        let mut used_headings = BTreeSet::new();
        for section in &sections {
            let Some((heading_text, raw_slug)) = &section.heading else {
                continue;
            };
            let prose = join_prose(&section.prose);
            if prose.len() < MIN_SECTION_PROSE || is_boilerplate_heading(heading_text) {
                continue;
            }
            let slug_source = if raw_slug.is_empty() {
                heading_text.as_str()
            } else {
                raw_slug.as_str()
            };
            let slug = unique_slug(slug_source, &mut used_headings);
            let description = bounded(&prose, MAX_DESCRIPTION);
            let is_recipe = area == "recipes" && !section.code.is_empty();
            let Some(section_id) = entity_id(
                if is_recipe { "recipe" } else { "concept" },
                &segments,
                Some(&slug),
            ) else {
                continue;
            };
            let mut common = common_metadata(
                section_id.clone(),
                if is_recipe {
                    EntityType::Recipe
                } else {
                    EntityType::Concept
                },
                heading_text.clone(),
                description.clone(),
                &source,
                credit.clone(),
                &area,
            );
            common.relationships.push(RelationshipRef {
                relation: RelationshipType::RelatedTo,
                target: page_id.clone(),
            });
            let entity = if is_recipe {
                recipe_entity(
                    common,
                    description,
                    section.code.first().cloned().unwrap_or_default(),
                )
            } else {
                Entity::Concept(BasicEntity {
                    common,
                    detail: Some(bounded(&prose, MAX_DETAIL)),
                    examples: bounded_examples(&section.code),
                })
            };
            page_relationships.push(RelationshipRef {
                relation: RelationshipType::RelatedTo,
                target: section_id,
            });
            produced.push(entity);
        }

        if let Some(Entity::Concept(basic)) = produced.first_mut() {
            basic.common.relationships = page_relationships;
        }

        for entity in produced {
            let id = entity.id().to_string();
            if existing_ids.contains(&id) {
                report.skipped_existing += 1;
                continue;
            }
            if !seen_ids.insert(id.clone()) {
                errors.push(format!("duplicate guide ID: {id}"));
                continue;
            }
            candidates.push(entity);
        }
    }

    let valid_targets: BTreeSet<String> = existing_ids
        .iter()
        .map(String::as_str)
        .chain(candidates.iter().map(Entity::id))
        .map(str::to_string)
        .collect();
    for entity in &mut candidates {
        if let Entity::Concept(basic) = entity {
            basic.common.relationships.retain(|rel| {
                rel.relation != RelationshipType::RelatedTo || valid_targets.contains(&rel.target)
            });
        }
    }

    if !errors.is_empty() {
        return Err(IngestionError::ValidationFailed(errors));
    }
    report.candidates = candidates.len();
    Ok(IngestResult { report, candidates })
}

/// Normalize an internal `strudel.cc` URL or root-relative href to a canonical
/// page URL without query or fragment; return `None` for anchors and external URLs.
fn normalize_guide_url(raw: &str) -> Option<String> {
    let rest = raw
        .strip_prefix("https://strudel.cc/")
        .or_else(|| raw.strip_prefix("http://strudel.cc/"))
        .or_else(|| raw.strip_prefix('/'))?;
    let path = rest.split(['#', '?']).next()?.trim_matches('/');
    if path.is_empty()
        || path.contains("://")
        || path.starts_with('/')
        || path.split('/').any(|segment| segment == "..")
    {
        return None;
    }
    Some(format!("https://strudel.cc/{path}/"))
}

fn common_metadata(
    id: String,
    entity_type: EntityType,
    name: String,
    description: String,
    source_id: &str,
    attribution: String,
    area: &str,
) -> EntityCommon {
    EntityCommon {
        id: EntityId::new(id).expect("generated canonical ID"),
        entity_type,
        name,
        description: Some(description),
        attribution: Some(attribution),
        aliases: Vec::new(),
        categories: vec!["guide".to_string(), area.to_string()],
        tags: vec!["guide".to_string()],
        package: None,
        sources: vec![SourceRef {
            source_id: SourceId::new(source_id).expect("validated source ID"),
        }],
        relationships: Vec::new(),
        verification: VerificationStatus::DocumentationDerived,
        version: None,
        version_metadata: Default::default(),
        schema_version: "1".to_string(),
    }
}

fn recipe_entity(common: EntityCommon, purpose: String, code: String) -> Entity {
    let value = serde_json::to_value(RecipeEntity {
        common,
        purpose: Some(purpose),
        code,
        complexity: Complexity::Beginner,
        required_concepts: Vec::new(),
        functions_used: Vec::new(),
        packages_required: Vec::new(),
        expected_behavior: None,
    })
    .expect("serializable recipe");
    serde_json::from_value(value).expect("valid recipe entity")
}

fn source_credit(atlas: &Atlas, source_id: &str) -> Option<String> {
    let record = atlas
        .sources()
        .iter()
        .find(|item| item.source_id.as_str() == source_id)?;
    let mut parts = vec![record.name.clone()];
    if let Some(url) = &record.url
        && !url.is_empty()
    {
        parts.push(url.clone());
    }
    if let Some(license) = &record.license {
        parts.push(license.clone());
    }
    if let Some(attribution) = &record.attribution
        && !attribution.is_empty()
    {
        parts.push(attribution.clone());
    }
    Some(parts.join(" — "))
}

fn url_segments(url: &str) -> Option<(String, String)> {
    let rest = url
        .strip_prefix("https://strudel.cc/")?
        .trim_end_matches('/');
    let segments: Vec<String> = rest
        .split('/')
        .map(sanitize_segment)
        .collect::<Option<Vec<_>>>()?;
    if segments.is_empty() {
        return None;
    }
    let area = segments[0].clone();
    Some((segments.join("."), area))
}

fn entity_id(prefix: &str, segments: &str, suffix: Option<&str>) -> Option<String> {
    let mut id = format!("{prefix}.{segments}");
    if let Some(suffix) = suffix {
        id.push('.');
        id.push_str(suffix);
    }
    EntityId::new(&id).ok().map(|_| id)
}

fn sanitize_segment(raw: &str) -> Option<String> {
    let mut slug = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if matches!(ch, '-' | '_' | ' ' | '.') && !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    let slug = if slug.starts_with(|c: char| c.is_ascii_digit()) {
        format!("s-{slug}")
    } else {
        slug.to_string()
    };
    if slug.is_empty() { None } else { Some(slug) }
}

fn is_boilerplate_heading(heading: &str) -> bool {
    matches!(
        heading.trim().to_ascii_lowercase().as_str(),
        "arguments"
            | "parameters"
            | "returns"
            | "return"
            | "examples"
            | "example"
            | "syntax"
            | "signature"
            | "description"
            | "notes"
            | "see also"
    )
}

fn unique_slug(raw: &str, used: &mut BTreeSet<String>) -> String {
    let base = sanitize_segment(raw).unwrap_or_else(|| "section".to_string());
    let mut slug = base.clone();
    let mut index = 2;
    while !used.insert(slug.clone()) {
        slug = format!("{base}-{index}");
        index += 1;
    }
    slug
}

#[derive(Clone)]
enum CaptureKind {
    Heading { level: u8, id: Option<String> },
    Prose,
    Code,
}

struct Frame {
    name: String,
    excluded: bool,
    capture: Option<(CaptureKind, String)>,
}

fn extract_blocks(html: &str) -> Option<Vec<Block>> {
    let article_start = html.find("<article")?;
    let article_end = html[article_start..]
        .find("</article>")
        .map(|offset| article_start + offset + "</article>".len())
        .unwrap_or(html.len());
    let article = &html[article_start..article_end];
    let prose_start = article.find("<div class=\"prose").unwrap_or(0);
    let source = &article[prose_start..];

    let mut blocks = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut text_start = 0;
    let mut cursor = 0;

    while let Some(relative) = source[cursor..].find('<') {
        let tag_start = cursor + relative;
        append_text(source, text_start, tag_start, &mut stack);
        text_start = tag_start;

        if source[tag_start..].starts_with("<!--") {
            let Some(end) = source[tag_start..].find("-->") else {
                break;
            };
            text_start = tag_start + end + 3;
            cursor = text_start;
            continue;
        }

        let Some(tag_end) = find_tag_end(source, tag_start) else {
            break;
        };
        let raw = &source[tag_start + 1..tag_end - 1];
        text_start = tag_end;
        cursor = tag_end;

        if raw.starts_with('!') {
            continue;
        }
        let (name, attributes) = split_tag(raw);
        let lower = name.to_ascii_lowercase();
        if lower.is_empty() {
            continue;
        }

        if raw.starts_with('/') {
            if let Some(index) = stack.iter().rposition(|frame| frame.name == lower) {
                while stack.len() > index {
                    if let Some(frame) = stack.pop()
                        && let Some((kind, buffer)) = frame.capture
                    {
                        emit_capture(kind, &buffer, &mut blocks);
                    }
                }
            }
            continue;
        }

        if matches!(
            lower.as_str(),
            "br" | "hr"
                | "img"
                | "input"
                | "meta"
                | "link"
                | "source"
                | "area"
                | "base"
                | "col"
                | "embed"
                | "param"
                | "track"
                | "wbr"
        ) || raw.trim_end().ends_with('/')
        {
            continue;
        }

        let excluded = stack.iter().any(|frame| frame.excluded)
            || matches!(
                lower.as_str(),
                "script"
                    | "style"
                    | "svg"
                    | "button"
                    | "nav"
                    | "aside"
                    | "template"
                    | "iframe"
                    | "noscript"
            );

        if !excluded && lower == "a" {
            if let Some(href) = attribute(attributes, "href") {
                let href = decode_entities(&href);
                if !href.starts_with('#') && !href.is_empty() {
                    blocks.push(Block::Link(href));
                }
            }
        }

        let capture = if excluded {
            None
        } else {
            match lower.as_str() {
                "h1" | "h2" | "h3" | "h4" => {
                    let level = lower
                        .chars()
                        .last()
                        .and_then(|c| c.to_digit(10))
                        .unwrap_or(3) as u8;
                    Some(CaptureKind::Heading {
                        level,
                        id: attribute(attributes, "id").map(|id| decode_entities(&id)),
                    })
                }
                "p" | "li" | "blockquote" => Some(CaptureKind::Prose),
                "pre" => Some(CaptureKind::Code),
                _ => None,
            }
        };
        stack.push(Frame {
            name: lower,
            excluded,
            capture: capture.map(|kind| (kind, String::new())),
        });
    }

    append_text(source, text_start, source.len(), &mut stack);
    while let Some(frame) = stack.pop()
        && let Some((kind, buffer)) = frame.capture
    {
        emit_capture(kind, &buffer, &mut blocks);
    }

    if blocks.is_empty() {
        None
    } else {
        Some(blocks)
    }
}

fn append_text(source: &str, start: usize, end: usize, stack: &mut [Frame]) {
    if start >= end || stack.iter().any(|frame| frame.excluded) {
        return;
    }
    if let Some(frame) = stack.iter_mut().rev().find(|frame| frame.capture.is_some())
        && let Some((_, buffer)) = &mut frame.capture
    {
        buffer.push_str(&source[start..end]);
    }
}

fn emit_capture(kind: CaptureKind, buffer: &str, blocks: &mut Vec<Block>) {
    let clean = sanitize_text(&decode_entities(buffer)).trim().to_string();
    if clean.is_empty() {
        return;
    }
    match kind {
        CaptureKind::Code => {
            // Omit over-long snippets instead of appending an ellipsis that
            // would turn published Strudel code into invalid syntax.
            if clean.chars().count() <= MAX_CODE {
                blocks.push(Block::Code(clean));
            }
        }
        CaptureKind::Prose => blocks.push(Block::Prose(bounded(&clean, MAX_TEXT_BLOCK))),
        CaptureKind::Heading { level, id } => blocks.push(Block::Heading {
            level,
            id,
            text: bounded(&clean, MAX_TEXT_BLOCK),
        }),
    }
}

fn find_tag_end(source: &str, start: usize) -> Option<usize> {
    let mut quote = None;
    for (offset, ch) in source[start..].char_indices() {
        match ch {
            '"' | '\'' if quote == Some(ch) => quote = None,
            '"' | '\'' if quote.is_none() => quote = Some(ch),
            '>' if quote.is_none() => return Some(start + offset + 1),
            _ => {}
        }
    }
    None
}

fn split_tag(raw: &str) -> (&str, &str) {
    let trimmed = raw.trim_start_matches('/').trim();
    let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
    (&trimmed[..end], &trimmed[end..])
}

fn attribute(attributes: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = attributes.find(&needle)? + needle.len();
    let rest = &attributes[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn decode_entities(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '&' {
            out.push(ch);
            continue;
        }
        let mut entity = String::new();
        while let Some(&next) = chars.peek() {
            if next == ';' {
                chars.next();
                break;
            }
            if entity.len() > 10 {
                break;
            }
            entity.push(chars.next().unwrap());
        }
        let decoded = match entity.as_str() {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" | "#x27" => Some('\''),
            "nbsp" => Some(' '),
            "mdash" => Some('—'),
            "ndash" => Some('–'),
            "hellip" => Some('…'),
            other if other.starts_with("#x") || other.starts_with("#X") => {
                u32::from_str_radix(&other[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            other if other.starts_with('#') => {
                other[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(decoded) = decoded {
            out.push(decoded);
        }
    }
    out
}

fn group_sections(blocks: Vec<Block>) -> (Option<String>, Vec<Section>) {
    let mut title = None;
    let mut sections: Vec<Section> = Vec::new();
    for block in blocks {
        match block {
            Block::Heading { level, id, text } => {
                if level == 1 {
                    title = Some(text.clone());
                }
                sections.push(Section {
                    heading: if level == 1 {
                        None
                    } else {
                        Some((text, id.unwrap_or_default()))
                    },
                    prose: Vec::new(),
                    code: Vec::new(),
                    links: Vec::new(),
                });
            }
            Block::Prose(text) => {
                if let Some(section) = sections.last_mut() {
                    section.prose.push(text);
                }
            }
            Block::Code(code) => {
                if let Some(section) = sections.last_mut() {
                    section.code.push(code);
                }
            }
            Block::Link(link) => {
                if let Some(section) = sections.last_mut()
                    && !section.links.contains(&link)
                {
                    section.links.push(link);
                }
            }
        }
    }
    (title, sections)
}

fn join_prose(prose: &[String]) -> String {
    prose.join("\n\n")
}

fn collect_prose(sections: &[Section]) -> String {
    let mut parts = Vec::new();
    for section in sections {
        if let Some((heading, _)) = &section.heading {
            parts.push(heading.clone());
        }
        parts.extend(section.prose.iter().cloned());
    }
    join_prose(&parts)
}

fn bounded(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit).collect();
    let trimmed = out.trim_end().len();
    out.truncate(trimmed);
    out.push('…');
    out
}

fn bounded_examples(code: &[String]) -> Vec<Example> {
    code.iter()
        .take(MAX_EXAMPLES)
        .map(|snippet| Example {
            name: None,
            code: snippet.clone(),
            description: None,
            verification: None,
        })
        .collect()
}
