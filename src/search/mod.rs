//! Deterministic local search and ranking for Atlas.

use std::cmp;

use serde::Serialize;

use crate::model::{Entity, EntityCommon, EntityType, VerificationStatus};

/// Kind of match that produced a search result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchType {
    /// Exact canonical ID match.
    ExactId,
    /// Exact canonical name match.
    ExactName,
    /// Exact alias match.
    ExactAlias,
    /// ID or name prefix match.
    Prefix,
    /// Approximate spelling match.
    Fuzzy,
    /// Exact Mini-Notation symbol match.
    Symbol,
    /// Category text match.
    Category,
    /// Package text match.
    Package,
    /// Description text match.
    Description,
    /// Example code text match.
    Example,
}

impl MatchType {
    /// Deterministic rank priority; lower values rank earlier.
    pub fn priority(self) -> u8 {
        match self {
            MatchType::ExactId => 0,
            MatchType::ExactName => 1,
            MatchType::ExactAlias => 2,
            MatchType::Prefix => 3,
            MatchType::Symbol => 3,
            MatchType::Fuzzy => 4,
            MatchType::Category => 5,
            MatchType::Package => 5,
            MatchType::Description => 6,
            MatchType::Example => 7,
        }
    }
}

/// Optional filters applied to a search.
#[derive(Debug, Clone, Default)]
pub struct SearchFilters {
    /// Restrict results to this entity type.
    pub entity_type: Option<EntityType>,
    /// Restrict results to this category (case-insensitive).
    pub category: Option<String>,
    /// Restrict results to this package.
    pub package: Option<String>,
    /// Restrict results to this tag (case-insensitive).
    pub tag: Option<String>,
    /// Restrict results to this verification status.
    pub verification: Option<VerificationStatus>,
}

/// A single search result.
#[derive(Debug, Clone)]
pub struct SearchResult {
    /// Canonical ID of the matched entity.
    pub entity_id: String,
    /// Canonical display name.
    pub name: String,
    /// Entity type of the matched record.
    pub entity_type: EntityType,
    /// Short description, if available.
    pub description: Option<String>,
    /// Best match kind that produced this result.
    pub match_type: MatchType,
    /// Deterministic match score; higher is stronger within a match type.
    pub score: i32,
    /// First category label, if present.
    pub category: Option<String>,
    /// Owning package, if known.
    pub package: Option<String>,
    /// Verification status of the matched entity.
    pub verification: VerificationStatus,
}

/// Bounded Levenshtein edit distance; returns `max + 1` once `max` is exceeded.
fn edit_distance_bounded(a: &str, b: &str, max: usize) -> usize {
    if a == b {
        return 0;
    }
    let a_len = a.chars().count();
    let b_len = b.chars().count();
    if a_len.abs_diff(b_len) > max {
        return max + 1;
    }
    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        let mut row_min = curr[0];
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            curr[j + 1] = cmp::min(cmp::min(curr[j] + 1, prev[j + 1] + 1), prev[j] + cost);
            row_min = cmp::min(row_min, curr[j + 1]);
        }
        if row_min > max {
            return max + 1;
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

/// Levenshtein edit distance.
pub fn edit_distance(a: &str, b: &str) -> usize {
    if a == b {
        return 0;
    }
    if a.is_empty() {
        return b.chars().count();
    }
    if b.is_empty() {
        return a.chars().count();
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            curr[j + 1] = cmp::min(cmp::min(curr[j] + 1, prev[j + 1] + 1), prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

fn lower(s: &str) -> String {
    s.to_lowercase()
}

fn consider(best: &mut Option<(MatchType, i32)>, candidate: (MatchType, i32)) {
    if best
        .as_ref()
        .map(|b| candidate.0.priority() < b.0.priority())
        .unwrap_or(true)
    {
        *best = Some(candidate);
    }
}

fn emit_result(entity: &Entity, best: (MatchType, i32)) -> SearchResult {
    let common = entity.common();
    SearchResult {
        entity_id: common.id.as_str().to_string(),
        name: common.name.clone(),
        entity_type: common.entity_type,
        description: common.description.clone(),
        match_type: best.0,
        score: best.1,
        category: common.categories.first().cloned(),
        package: common.package.clone(),
        verification: common.verification,
    }
}

fn passes_filters(common: &EntityCommon, filters: &SearchFilters) -> bool {
    if let Some(t) = filters.entity_type
        && common.entity_type != t
    {
        return false;
    }
    if let Some(cat) = &filters.category
        && !common
            .categories
            .iter()
            .any(|c| c.eq_ignore_ascii_case(cat))
    {
        return false;
    }
    if let Some(pkg) = &filters.package
        && common.package.as_deref() != Some(pkg.as_str())
    {
        return false;
    }
    if let Some(tag) = &filters.tag
        && !common.tags.iter().any(|t| t.eq_ignore_ascii_case(tag))
    {
        return false;
    }
    if let Some(v) = filters.verification
        && common.verification != v
    {
        return false;
    }
    true
}

/// Search a slice of entities.
pub fn search_entities<'a>(
    entities: impl Iterator<Item = &'a Entity>,
    query: &str,
    filters: &SearchFilters,
    limit: usize,
) -> Vec<SearchResult> {
    let q = lower(query.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let q_len = q.chars().count();
    let fuzzy_threshold = if q_len <= 4 {
        1
    } else {
        (q_len / 3).clamp(1, 3)
    };

    let mut results: Vec<SearchResult> = Vec::new();

    for entity in entities {
        let common = entity.common();
        if !passes_filters(common, filters) {
            continue;
        }

        let mut best: Option<(MatchType, i32)> = None;
        let id_l = lower(common.id.as_str());
        let name_l = lower(&common.name);

        if id_l == q {
            best = Some((MatchType::ExactId, 1000));
        } else {
            if name_l == q {
                consider(&mut best, (MatchType::ExactName, 900));
            }
            if common.aliases.iter().any(|a| lower(a) == q) {
                consider(&mut best, (MatchType::ExactAlias, 850));
            }
            if let Some(sym) = entity_symbol(entity)
                && lower(sym) == q
            {
                consider(&mut best, (MatchType::Symbol, 950));
            }
            if id_l.starts_with(&q) || name_l.starts_with(&q) {
                consider(&mut best, (MatchType::Prefix, 800));
            }
        }

        // A match at priority <= Fuzzy cannot be displaced by any weaker check
        // below, so skip Levenshtein and text containment work for that entity.
        if let Some(b) = best
            && b.0.priority() <= MatchType::Fuzzy.priority()
        {
            results.push(emit_result(entity, b));
            continue;
        }

        let dist_name = edit_distance_bounded(&q, &name_l, fuzzy_threshold);
        let dist_id = edit_distance_bounded(&q, &id_l, fuzzy_threshold);
        let dist = dist_name.min(dist_id);
        if dist > 0 && dist <= fuzzy_threshold {
            consider(&mut best, (MatchType::Fuzzy, 700 - dist as i32 * 50));
        }

        if let Some(b) = best
            && b.0.priority() <= MatchType::Category.priority()
        {
            results.push(emit_result(entity, b));
            continue;
        }
        if common.categories.iter().any(|c| lower(c).contains(&q)) {
            consider(&mut best, (MatchType::Category, 600));
        }

        if let Some(b) = best
            && b.0.priority() <= MatchType::Package.priority()
        {
            results.push(emit_result(entity, b));
            continue;
        }
        if common
            .package
            .as_deref()
            .map(|p| lower(p).contains(&q))
            .unwrap_or(false)
        {
            consider(&mut best, (MatchType::Package, 580));
        }

        if let Some(b) = best
            && b.0.priority() <= MatchType::Description.priority()
        {
            results.push(emit_result(entity, b));
            continue;
        }
        if common
            .description
            .as_deref()
            .map(|d| lower(d).contains(&q))
            .unwrap_or(false)
        {
            consider(&mut best, (MatchType::Description, 500));
        }
        if best.is_none() && entity_examples_contain(entity, &q) {
            best = Some((MatchType::Example, 400));
        }

        if let Some(b) = best {
            results.push(emit_result(entity, b));
        }
    }

    results.sort_by(|a, b| {
        let pa = a.match_type.priority();
        let pb = b.match_type.priority();
        if pa != pb {
            return pa.cmp(&pb);
        }
        if a.score != b.score {
            return b.score.cmp(&a.score);
        }
        a.entity_id.cmp(&b.entity_id)
    });

    if limit > 0 && results.len() > limit {
        results.truncate(limit);
    }
    results
}

fn entity_symbol(entity: &Entity) -> Option<&str> {
    // MiniNotationEntity has symbol field but Entity variant doesn't expose; use common?
    // We stored as MiniNotationOperator/Construct -> MiniNotationEntity. Need access.
    match entity {
        Entity::MiniNotationOperator(e) => Some(&e.symbol),
        Entity::MiniNotationConstruct(e) => Some(&e.symbol),
        _ => None,
    }
}

fn entity_examples_contain(entity: &Entity, q: &str) -> bool {
    // Check embedded examples code in common? Examples are in domain structs.
    let codes: Vec<&str> = match entity {
        Entity::Function(e) => e.details.examples.iter().map(|x| x.code.as_str()).collect(),
        Entity::Method(e) => e.details.examples.iter().map(|x| x.code.as_str()).collect(),
        Entity::MiniNotationOperator(e) | Entity::MiniNotationConstruct(e) => {
            e.examples.iter().map(|x| x.code.as_str()).collect()
        }
        Entity::Example(e) => vec![e.code.as_str()],
        _ => Vec::new(),
    };
    codes.iter().any(|c| lower(c).contains(q))
}

#[cfg(test)]
mod tests {
    use super::{edit_distance, edit_distance_bounded};

    #[test]
    fn bounded_edit_distance_agrees_with_full_distance_up_to_threshold() {
        let pairs = [
            ("jux", "jux"),
            ("juxx", "jux"),
            ("pattern", "patern"),
            ("sound", "sund"),
            ("abcdefgh", "abxdefgh"),
            ("", "abc"),
            ("abc", ""),
            ("completely-different", "unrelated-text"),
        ];
        for (a, b) in pairs {
            let full = edit_distance(a, b);
            for max in 0..=4 {
                let bounded = edit_distance_bounded(a, b, max);
                if full <= max {
                    assert_eq!(bounded, full, "({a}, {b}, max {max})");
                } else {
                    assert!(bounded > max, "({a}, {b}, max {max})");
                }
            }
        }
    }
}
