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

    let mut results: Vec<SearchResult> = Vec::new();

    for entity in entities {
        let common = entity.common();
        if !passes_filters(common, filters) {
            continue;
        }

        // Determine best match.
        let mut best: Option<(MatchType, i32)> = None;

        let id_l = lower(common.id.as_str());
        let name_l = lower(&common.name);

        // Exact ID
        if id_l == q {
            best = Some((MatchType::ExactId, 1000));
        }
        // Exact name
        if name_l == q {
            let cand = (MatchType::ExactName, 900);
            if best
                .as_ref()
                .map(|b| cand.0.priority() < b.0.priority())
                .unwrap_or(true)
            {
                best = Some(cand);
            }
        }
        // Exact alias
        if common.aliases.iter().any(|a| lower(a) == q) {
            let cand = (MatchType::ExactAlias, 850);
            if best
                .as_ref()
                .map(|b| cand.0.priority() < b.0.priority())
                .unwrap_or(true)
            {
                best = Some(cand);
            }
        }

        // Symbol (mini-notation)
        if let Some(sym) = entity_symbol(entity)
            && lower(sym) == q
        {
            let cand = (MatchType::Symbol, 950);
            if best
                .as_ref()
                .map(|b| cand.0.priority() <= b.0.priority())
                .unwrap_or(true)
                && best.as_ref().map(|b| cand.1 > b.1).unwrap_or(true)
            {
                // prefer symbol exact over exact name? keep exact id priority
                if best
                    .as_ref()
                    .map(|b| b.0.priority() > cand.0.priority())
                    .unwrap_or(true)
                {
                    best = Some(cand);
                }
            }
        }

        // Prefix
        if id_l.starts_with(&q) || name_l.starts_with(&q) {
            let cand = (MatchType::Prefix, 800);
            if best
                .as_ref()
                .map(|b| b.0.priority() > cand.0.priority())
                .unwrap_or(true)
            {
                best = Some(cand);
            }
        }

        // Fuzzy on name/id
        let dist_name = edit_distance(&q, &name_l);
        let dist_id = edit_distance(&q, &id_l);
        let dist = dist_name.min(dist_id);
        let threshold = if q.chars().count() <= 4 {
            1
        } else {
            (q.chars().count() / 3).clamp(1, 3)
        };
        if dist > 0 && dist <= threshold {
            let score = 700 - (dist as i32 * 50);
            let cand = (MatchType::Fuzzy, score);
            if best
                .as_ref()
                .map(|b| b.0.priority() > cand.0.priority())
                .unwrap_or(true)
            {
                best = Some(cand);
            }
        }

        // Category match
        if common.categories.iter().any(|c| lower(c).contains(&q)) {
            let cand = (MatchType::Category, 600);
            if best
                .as_ref()
                .map(|b| b.0.priority() > cand.0.priority())
                .unwrap_or(true)
            {
                best = Some(cand);
            }
        }
        // Package match
        if common
            .package
            .as_deref()
            .map(|p| lower(p).contains(&q))
            .unwrap_or(false)
        {
            let cand = (MatchType::Package, 580);
            if best
                .as_ref()
                .map(|b| b.0.priority() > cand.0.priority())
                .unwrap_or(true)
            {
                best = Some(cand);
            }
        }
        // Description match
        if common
            .description
            .as_deref()
            .map(|d| lower(d).contains(&q))
            .unwrap_or(false)
        {
            let cand = (MatchType::Description, 500);
            if best
                .as_ref()
                .map(|b| b.0.priority() > cand.0.priority())
                .unwrap_or(true)
            {
                best = Some(cand);
            }
        }
        // Example match (code)
        if entity_examples_contain(entity, &q) {
            let cand = (MatchType::Example, 400);
            if best
                .as_ref()
                .map(|b| b.0.priority() > cand.0.priority())
                .unwrap_or(true)
            {
                best = Some(cand);
            }
        }

        if let Some((mt, score)) = best {
            results.push(SearchResult {
                entity_id: common.id.as_str().to_string(),
                name: common.name.clone(),
                entity_type: common.entity_type,
                description: common.description.clone(),
                match_type: mt,
                score,
                category: common.categories.first().cloned(),
                package: common.package.clone(),
                verification: common.verification,
            });
        }
    }

    // Sort: priority asc, score desc, id asc.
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
