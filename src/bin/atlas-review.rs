//! Opt-in candidate review wizard for Strudel Atlas.
//!
//! This binary is never part of `check`, `verify` or CI. It records operator
//! verdicts and writes a promotion proposal; it never modifies `data/`.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::{CommandFactory, Parser};
use strudel_atlas::ingestion::load_candidates;
use strudel_atlas::review::{
    ReviewCase, Tier, Verdict, VerdictRecord, append_verdict, build_catalog, load_verdicts,
    render_case, write_case_fixture, write_proposal,
};

#[derive(Parser)]
#[command(
    name = "atlas-review",
    version,
    about = "Opt-in candidate review wizard"
)]
struct Cli {
    /// Directory containing unreviewed candidate JSON files.
    #[arg(long, default_value = "candidates")]
    candidates: PathBuf,
    /// Run the interactive review loop.
    #[arg(long)]
    run: bool,
    /// List the catalog without recording verdicts.
    #[arg(long)]
    list: bool,
    /// Restrict to one case ID or candidate ID substring.
    #[arg(long)]
    only: Option<String>,
    /// Restrict to one tier: baseline, core, methods, edge or full.
    #[arg(long)]
    tier: Option<String>,
    /// Skip cases already present in the results log.
    #[arg(long)]
    resume: bool,
    /// Accepted for compatibility; this wizard launches no external app.
    #[arg(long)]
    no_launch: bool,
    /// JSONL verdict log.
    #[arg(long, default_value = "candidates/review-results.jsonl")]
    results: PathBuf,
    /// Promotion proposal output.
    #[arg(long, default_value = "candidates/review-proposal.json")]
    proposal: PathBuf,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let candidates = load_candidates(&cli.candidates)?;
    let entities: BTreeMap<_, _> = candidates
        .iter()
        .map(|entity| (entity.id().to_string(), entity))
        .collect();
    let catalog = build_catalog(&candidates);

    let tier = match cli.tier.as_deref() {
        None => None,
        Some("baseline") | Some("1") => Some(Tier::Baseline),
        Some("core") | Some("2") => Some(Tier::Core),
        Some("methods") | Some("3") => Some(Tier::Methods),
        Some("edge") | Some("4") => Some(Tier::Edge),
        Some("full") | Some("5") => Some(Tier::Full),
        Some(other) => return Err(format!("unknown tier: {other}").into()),
    };

    let mut cases: Vec<&ReviewCase> = catalog
        .iter()
        .filter(|case| tier.is_none_or(|value| case.tier == value))
        .filter(|case| {
            cli.only.as_ref().is_none_or(|needle| {
                case.case_id.contains(needle) || case.candidate_id.contains(needle)
            })
        })
        .collect();

    if cli.list {
        for case in &cases {
            println!(
                "{}  {:8}  complexity {}  {}",
                case.case_id,
                case.tier.as_str(),
                case.complexity,
                case.title
            );
        }
        println!("{} cases", cases.len());
        return Ok(());
    }

    if !cli.run {
        Cli::command().print_help()?;
        println!();
        return Ok(());
    }

    if cli.no_launch {
        println!("note: this wizard launches no external app");
    }
    if tier.is_none() {
        println!("note: start with the baseline tier; do not skip ahead");
    }

    let done: std::collections::BTreeSet<String> = if cli.resume {
        load_verdicts(&cli.results)?
            .into_iter()
            .map(|record| record.case_id)
            .collect()
    } else {
        std::collections::BTreeSet::new()
    };
    cases.retain(|case| !done.contains(&case.case_id));

    let fixture_dir = cli
        .results
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("cases");

    for case in &cases {
        let Some(entity) = entities.get(&case.candidate_id) else {
            eprintln!("warning: candidate missing for {}", case.candidate_id);
            continue;
        };
        let fixture = write_case_fixture(case, entity, &fixture_dir)?;
        println!("=== {} ===", case.case_id);
        println!("fixture: {}", fixture.display());
        println!("{}", render_case(case, entity));

        let (verdict, note) = prompt(case)?;
        let record = VerdictRecord {
            version: strudel_atlas::review::RESULTS_VERSION,
            timestamp: strudel_atlas::review::iso_timestamp(),
            case_id: case.case_id.clone(),
            status: verdict.status().to_string(),
            note,
            title: Some(case.title.clone()),
            tier: Some(case.tier),
        };
        append_verdict(&cli.results, &record)?;

        println!("--- recorded: {} ({}) ---", case.case_id, record.status);
        println!(
            "candidate: {}  tier: {}  complexity: {}",
            case.case_id,
            case.tier.as_str(),
            case.complexity
        );
        if verdict == Verdict::Quit {
            break;
        }
    }

    let records = load_verdicts(&cli.results)?;
    write_proposal(&cli.proposal, &records, &catalog)?;
    println!("proposal: {}", cli.proposal.display());
    println!("results: {}", cli.results.display());
    Ok(())
}

fn prompt(case: &ReviewCase) -> Result<(Verdict, Option<String>), Box<dyn std::error::Error>> {
    let stdin = io::stdin();
    loop {
        print!("verdict [a]ccept / [r]eject / [d]efer / [n]ote / [q]uit: ");
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin.read_line(&mut line)? == 0 {
            return Ok((Verdict::Quit, Some("end of input".to_string())));
        }
        let trimmed = line.trim();
        if let Some(verdict) = Verdict::parse(trimmed) {
            let note = if matches!(verdict, Verdict::Reject | Verdict::Defer | Verdict::Note) {
                print!("note: ");
                io::stdout().flush()?;
                let mut note = String::new();
                if stdin.read_line(&mut note)? == 0 {
                    None
                } else {
                    let value = note.trim().to_string();
                    (!value.is_empty()).then_some(value)
                }
            } else {
                None
            };
            return Ok((verdict, note));
        }
        println!(
            "invalid verdict; expected a, r, d, n or q (case {})",
            case.case_id
        );
    }
}
