//! Opt-in candidate review wizard helpers.
//!
//! The catalog, renderers and record helpers are pure and importable so tests
//! can assert their structure without launching the wizard. Nothing in this
//! module writes canonical data under `data/`.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;

use crate::model::{Entity, EntityType};

pub const RESULTS_VERSION: u32 = 1;

/// Escalating review tiers; the discriminant is the monotonic complexity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Baseline,
    Core,
    Methods,
    Edge,
    Full,
}

impl Tier {
    pub fn complexity(self) -> u8 {
        match self {
            Self::Baseline => 1,
            Self::Core => 2,
            Self::Methods => 3,
            Self::Edge => 4,
            Self::Full => 5,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Core => "core",
            Self::Methods => "methods",
            Self::Edge => "edge",
            Self::Full => "full",
        }
    }
}

/// One review case with self-contained steps and repeatable commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewCase {
    pub case_id: String,
    pub candidate_id: String,
    pub tier: Tier,
    pub complexity: u8,
    pub title: String,
    pub steps: Vec<String>,
    pub check: String,
    pub commands: Vec<String>,
}

/// Operator verdict for one case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Accept,
    Reject,
    Defer,
    Note,
    Quit,
}

impl Verdict {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "a" | "accept" => Some(Self::Accept),
            "r" | "reject" => Some(Self::Reject),
            "d" | "defer" => Some(Self::Defer),
            "n" | "note" => Some(Self::Note),
            "q" | "quit" => Some(Self::Quit),
            _ => None,
        }
    }

    pub fn status(self) -> &'static str {
        match self {
            Self::Accept => "accept",
            Self::Reject => "reject",
            Self::Defer => "defer",
            Self::Note => "note",
            Self::Quit => "quit",
        }
    }
}

/// One machine-readable verdict, appended as a single JSON line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerdictRecord {
    pub version: u32,
    pub timestamp: String,
    pub case_id: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<Tier>,
}

/// Failures in the review wizard's file handling.
#[derive(Debug, Error)]
pub enum ReviewError {
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid verdict record on line {line}: {message}")]
    InvalidRecord { line: usize, message: String },
}

/// Build a deterministic, escalating catalog from candidate entities.
pub fn build_catalog(candidates: &[Entity]) -> Vec<ReviewCase> {
    let mut sorted: Vec<&Entity> = candidates.iter().collect();
    sorted.sort_by_key(|entity| entity.id());

    let mut selected: BTreeSet<String> = BTreeSet::new();
    let mut cases = Vec::new();

    let mut add = |entity: &&Entity, tier: Tier, selected: &mut BTreeSet<String>| {
        if !selected.insert(entity.id().to_string()) {
            return;
        }
        cases.push(make_case(entity, tier));
    };

    for entity in sorted.iter().take(3) {
        add(entity, Tier::Baseline, &mut selected);
    }
    sorted
        .iter()
        .filter(|entity| {
            entity.common().entity_type == EntityType::Function
                && entity.common().package.as_deref() == Some("core")
        })
        .take(5)
        .for_each(|entity| add(entity, Tier::Core, &mut selected));
    sorted
        .iter()
        .filter(|entity| entity.common().entity_type == EntityType::Method)
        .take(5)
        .for_each(|entity| add(entity, Tier::Methods, &mut selected));
    sorted
        .iter()
        .filter(|entity| {
            !entity.common().aliases.is_empty()
                || entity.common().package.is_none()
                || entity.common().categories.is_empty()
        })
        .take(5)
        .for_each(|entity| add(entity, Tier::Edge, &mut selected));
    for entity in &sorted {
        add(entity, Tier::Full, &mut selected);
    }

    cases
}

/// Render one case as a self-contained markdown fixture.
pub fn render_case(case: &ReviewCase, entity: &Entity) -> String {
    let pretty = serde_json::to_string_pretty(entity).unwrap_or_else(|_| "{}".to_string());
    let mut out = format!(
        "# {} ({})\n\nTier: {} (complexity {})\nCandidate: `{}`\n\n## Record\n\n```json\n{}\n```\n\n## Steps\n\n",
        case.title,
        case.case_id,
        case.tier.as_str(),
        case.complexity,
        case.candidate_id,
        pretty
    );
    for (index, step) in case.steps.iter().enumerate() {
        out.push_str(&format!("{}. {step}\n", index + 1));
    }
    out.push_str(&format!(
        "\nExpected check: {}\n\n## Repeatable commands\n\n",
        case.check
    ));
    for command in &case.commands {
        out.push_str(&format!("# {command}\n"));
    }
    out
}

/// Write a per-case fixture file so a verdict can be reproduced later.
pub fn write_case_fixture(
    case: &ReviewCase,
    entity: &Entity,
    dir: &Path,
) -> Result<PathBuf, ReviewError> {
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("{}.md", case.case_id));
    fs::write(&path, render_case(case, entity))?;
    Ok(path)
}

/// Append one verdict as a JSON line.
pub fn append_verdict(path: &Path, record: &VerdictRecord) -> Result<(), ReviewError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{}", serde_json::to_string(record)?)?;
    Ok(())
}

/// Read verdicts already recorded, used by `--resume`.
pub fn load_verdicts(path: &Path) -> Result<Vec<VerdictRecord>, ReviewError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path)?;
    let mut records = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let record: VerdictRecord =
            serde_json::from_str(line).map_err(|error| ReviewError::InvalidRecord {
                line: index + 1,
                message: error.to_string(),
            })?;
        records.push(record);
    }
    Ok(records)
}

/// Write a promotion proposal. This never modifies `data/`.
pub fn write_proposal(
    path: &Path,
    records: &[VerdictRecord],
    catalog: &[ReviewCase],
) -> Result<(), ReviewError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let titles: std::collections::BTreeMap<&str, &str> = catalog
        .iter()
        .map(|case| (case.case_id.as_str(), case.title.as_str()))
        .collect();
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    let mut deferred = Vec::new();
    for record in records {
        let entry = json!({
            "case_id": record.case_id,
            "title": titles.get(record.case_id.as_str()).copied().unwrap_or(""),
            "note": record.note,
        });
        match record.status.as_str() {
            "accept" => accepted.push(entry),
            "reject" => rejected.push(entry),
            "defer" => deferred.push(entry),
            _ => {}
        }
    }
    let proposal = json!({
        "version": RESULTS_VERSION,
        "generated_at": iso_timestamp(),
        "notice": "Proposal only. Promotion into data/ requires separate approval and validation.",
        "accepted": accepted,
        "rejected": rejected,
        "deferred": deferred,
    });
    fs::write(path, serde_json::to_string_pretty(&proposal)?)?;
    Ok(())
}

/// UTC timestamp in ISO 8601 form, without a date/time dependency.
pub fn iso_timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let days = seconds.div_euclid(86_400);
    let remainder = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        remainder / 3600,
        (remainder % 3600) / 60,
        remainder % 60
    )
}

fn make_case(entity: &Entity, tier: Tier) -> ReviewCase {
    let domain = match entity.common().entity_type {
        EntityType::Function => "functions",
        EntityType::Method => "methods",
        EntityType::MiniNotationOperator | EntityType::MiniNotationConstruct => "mini-notation",
        _ => "other",
    };
    ReviewCase {
        case_id: format!("case-{}", entity.id()),
        candidate_id: entity.id().to_string(),
        tier,
        complexity: tier.complexity(),
        title: format!("Review {}", entity.common().name),
        steps: vec![
            "Read the record and confirm the canonical ID matches the entity type prefix.".to_string(),
            "Confirm the description is Atlas-authored and contains no upstream prose or code.".to_string(),
            "Check aliases, signature, parameter types and return type against the pinned JSDoc entry.".to_string(),
            "Decide accept, reject or defer; add a short note for reject or defer.".to_string(),
        ],
        check: "Factual fields are correct, nothing duplicates canonical data, and provenance points to official.live-docs.".to_string(),
        commands: vec![
            format!("atlas info {}", entity.id()),
            format!(
                "python3 -c 'import json; d=json.load(open(\"candidates/{domain}/{}.json\")); print(d[\"description\"], d[\"aliases\"], d[\"signature\"], d[\"parameters\"], d[\"returns\"])'",
                entity.id()
            ),
        ],
    }
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 96_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_complexity_is_monotonic() {
        let tiers = [
            Tier::Baseline,
            Tier::Core,
            Tier::Methods,
            Tier::Edge,
            Tier::Full,
        ];
        for pair in tiers.windows(2) {
            assert!(pair[0].complexity() < pair[1].complexity());
        }
    }

    #[test]
    fn verdicts_parse_and_report_status() {
        assert_eq!(Verdict::parse(" a "), Some(Verdict::Accept));
        assert_eq!(Verdict::parse("reject"), Some(Verdict::Reject));
        assert_eq!(Verdict::parse("d"), Some(Verdict::Defer));
        assert_eq!(Verdict::parse("n"), Some(Verdict::Note));
        assert_eq!(Verdict::parse("q"), Some(Verdict::Quit));
        assert_eq!(Verdict::parse("maybe"), None);
        assert_eq!(Verdict::Accept.status(), "accept");
    }

    #[test]
    fn timestamp_is_iso_shaped() {
        let value = iso_timestamp();
        assert_eq!(value.len(), 20);
        assert!(value.ends_with('Z'));
        assert_eq!(value.as_bytes()[4], b'-');
        assert_eq!(value.as_bytes()[10], b'T');
    }
}
