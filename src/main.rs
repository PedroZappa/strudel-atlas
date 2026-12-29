//! Command-line interface for the Strudel Atlas reference knowledge base.
//!
//! The `atlas` binary consumes the public `strudel_atlas` library API. It
//! operates offline against a local dataset root (`--root`, default `.`).

#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

use std::path::{Path, PathBuf};

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use serde_json::json;

#[cfg(feature = "embedded-data")]
use strudel_atlas::embedded;
use strudel_atlas::model::EntityType;
use strudel_atlas::{Atlas, AtlasError, SearchFilters};

#[derive(Parser)]
#[command(name = "atlas", version, about = "Strudel Atlas reference CLI")]
struct Cli {
    /// Repository root containing data/ and sources/.
    #[arg(long, default_value = ".")]
    root: PathBuf,

    /// Output format.
    #[arg(long, value_enum, default_value = "human")]
    format: OutputFormat,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, ValueEnum)]
enum OutputFormat {
    Human,
    Json,
    Compact,
}

#[derive(Subcommand)]
enum Commands {
    Search {
        query: String,
        #[arg(long)]
        r#type: Option<String>,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        package: Option<String>,
        #[arg(long)]
        tag: Option<String>,
        #[arg(long)]
        limit: Option<usize>,
    },
    Info {
        entity: String,
    },
    Mini {
        symbol: String,
    },
    Package {
        name: String,
    },
    Related {
        entity: String,
    },
    Examples {
        query: String,
    },
    Validate,
    Export {
        #[arg(long, default_value = "json")]
        format: String,
    },
    Dataset {
        #[command(subcommand)]
        sub: DatasetCmd,
    },
    Candidates {
        #[command(subcommand)]
        sub: CandidatesCmd,
    },
    Ingest {
        /// Pinned live-docs JSON file, relative to --root or absolute.
        source: PathBuf,
        #[arg(long, default_value = "official.live-docs")]
        source_id: String,
        #[arg(long, default_value = "candidates")]
        out: PathBuf,
        /// Replace existing candidate files instead of skipping them.
        #[arg(long)]
        overwrite: bool,
        /// Refresh structured fields of existing records and add new ones.
        #[arg(long)]
        refresh: bool,
    },
    IngestGuides {
        /// Pinned guide snapshot JSON file, relative to --root or absolute.
        source: PathBuf,
        /// Source ID prefix; each page needs a `<prefix>.<url-path>` catalog entry.
        #[arg(long, default_value = "official.guide")]
        source_id: String,
        #[arg(long, default_value = "candidates")]
        out: PathBuf,
        /// Replace existing candidate files instead of skipping them.
        #[arg(long)]
        overwrite: bool,
    },
    Completions {
        shell: clap_complete::Shell,
    },
}

#[derive(Subcommand)]
enum CandidatesCmd {
    List,
    Validate,
    Promote {
        /// Write candidates into data/ and remove the promoted candidate files.
        #[arg(long)]
        apply: bool,
    },
}

#[derive(Subcommand)]
enum DatasetCmd {
    Info,
    Stats,
}

fn main() {
    let cli = Cli::parse();

    if let Commands::Completions { shell } = &cli.command {
        let mut cmd = Cli::command();
        clap_complete::generate(*shell, &mut cmd, "atlas", &mut std::io::stdout());
        std::process::exit(0);
    }

    let (atlas, using_embedded) = match open_atlas(&cli.root) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };

    if using_embedded
        && matches!(
            cli.command,
            Commands::Validate
                | Commands::Candidates { .. }
                | Commands::Ingest { .. }
                | Commands::IngestGuides { .. }
        )
    {
        eprintln!(
            "error: this command requires a dataset root containing data/ and sources/ (pass --root <PATH>)"
        );
        std::process::exit(1);
    }

    let code = match run(&atlas, &cli) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    };
    std::process::exit(code);
}

/// Reject candidate output paths inside the canonical dataset directory.
fn ensure_candidate_out(root: &Path, out: &Path) -> Result<(), String> {
    let data_root = root.join("data");
    let data_canon = data_root
        .canonicalize()
        .unwrap_or_else(|_| data_root.clone());
    let out_resolved = if out.is_absolute() {
        out.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| error.to_string())?
            .join(out)
    };
    // Canonicalize the nearest existing ancestor and append any remaining
    // components, so a symlinked parent cannot hide a path inside data/.
    let mut ancestor = out_resolved.as_path();
    let mut missing = Vec::new();
    while !ancestor.exists() {
        match (ancestor.file_name(), ancestor.parent()) {
            (Some(name), Some(parent)) => {
                missing.push(name.to_os_string());
                ancestor = parent;
            }
            _ => break,
        }
    }
    let mut out_canon = ancestor
        .canonicalize()
        .map_err(|error| format!("cannot resolve candidate output path: {error}"))?;
    for component in missing.iter().rev() {
        out_canon.push(component);
    }
    if out_canon.starts_with(&data_canon) {
        return Err("candidate output must be outside the canonical data/ directory".to_string());
    }
    Ok(())
}

/// Open a directory-backed dataset, falling back to the embedded artifacts for
/// read-only use when no `data/` directory is present.
fn open_atlas(root: &Path) -> Result<(Atlas, bool), String> {
    match Atlas::open(root) {
        Ok(atlas) => Ok((atlas, false)),
        Err(AtlasError::DatasetNotFound { .. }) => {
            #[cfg(feature = "embedded-data")]
            {
                let atlas = embedded::open().map_err(|error| error.to_string())?;
                Ok((atlas, true))
            }
            #[cfg(not(feature = "embedded-data"))]
            {
                Err(format!("dataset not found: {}", root.display()))
            }
        }
        Err(error) => Err(error.to_string()),
    }
}

fn run(atlas: &Atlas, cli: &Cli) -> Result<(), String> {
    match &cli.command {
        Commands::Search {
            query,
            r#type,
            category,
            package,
            tag,
            limit,
        } => {
            let mut filters = SearchFilters::default();
            if let Some(t) = r#type {
                let parsed: EntityType =
                    serde_json::from_value(serde_json::Value::String(t.clone()))
                        .map_err(|_| format!("unknown entity type: {t}"))?;
                filters.entity_type = Some(parsed);
            }
            filters.category = category.clone();
            filters.package = package.clone();
            filters.tag = tag.clone();
            let lim = limit.unwrap_or(20);
            let res = atlas.search(query, &filters, lim);
            match cli.format {
                OutputFormat::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&res_to_json(&res)?).map_err(|e| e.to_string())?
                ),
                OutputFormat::Compact => println!(
                    "{}",
                    serde_json::to_string(&res_to_json(&res)?).map_err(|e| e.to_string())?
                ),
                OutputFormat::Human => {
                    for r in &res {
                        println!(
                            "{}  {}  [{}]  {}",
                            r.entity_id,
                            strudel_atlas::text::sanitize_text(&r.name),
                            r.match_type_priority(),
                            strudel_atlas::text::sanitize_text(
                                r.description.as_deref().unwrap_or_default()
                            )
                        );
                    }
                    println!("{} results", res.len());
                }
            }
            Ok(())
        }
        Commands::Info { entity } => {
            let e = atlas.get(entity).or_else(|| atlas.resolve_alias(entity));
            match e {
                Some(ent) => {
                    let v = serde_json::to_value(ent).map_err(|e| e.to_string())?;
                    match cli.format {
                        OutputFormat::Json | OutputFormat::Compact => println!(
                            "{}",
                            if matches!(cli.format, OutputFormat::Compact) {
                                serde_json::to_string(&v).map_err(|e| e.to_string())?
                            } else {
                                serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
                            }
                        ),
                        OutputFormat::Human => {
                            println!("{}", ent.id());
                            println!(
                                "name: {}",
                                strudel_atlas::text::sanitize_text(&ent.common().name)
                            );
                            if let Some(d) = &ent.common().description {
                                println!("description: {}", strudel_atlas::text::sanitize_text(d));
                            }
                            println!("package: {:?}", ent.common().package);
                            println!("categories: {:?}", ent.common().categories);
                            println!("aliases: {:?}", ent.common().aliases);
                        }
                    }
                }
                None => return Err(format!("entity not found: {entity}")),
            }
            Ok(())
        }
        Commands::Mini { symbol } => {
            // find mini-notation entities whose symbol matches or contains
            let mut hits = Vec::new();
            for e in atlas.entities().values() {
                // MiniNotation entities have symbol field; check via serialized value
                let v = serde_json::to_value(e).map_err(|e| e.to_string())?;
                if let Some(sym) = v.get("symbol").and_then(|x| x.as_str())
                    && (sym == symbol || sym.contains(symbol))
                {
                    hits.push(e);
                }
            }
            if hits.is_empty() {
                // fallback search
                let res = atlas.search(symbol, &SearchFilters::default(), 20);
                for r in &res {
                    println!("{}", r.entity_id);
                }
            } else {
                for e in hits {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(e).map_err(|e| e.to_string())?
                    );
                }
            }
            Ok(())
        }
        Commands::Package { name } => {
            let key = if name.starts_with("package.") {
                name.clone()
            } else {
                format!("package.{name}")
            };
            if let Some(e) = atlas.get(&key) {
                println!(
                    "{}",
                    serde_json::to_string_pretty(e).map_err(|e| e.to_string())?
                );
            } else {
                // search by package name
                let res = atlas.search(name, &SearchFilters::default(), 5);
                for r in &res {
                    if r.entity_id.starts_with("package.")
                        && let Some(e) = atlas.get(&r.entity_id)
                    {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(e).map_err(|e| e.to_string())?
                        );
                    }
                }
            }
            Ok(())
        }
        Commands::Related { entity } => {
            let e = atlas.get(entity).or_else(|| atlas.resolve_alias(entity));
            match e {
                Some(ent) => {
                    let id = ent.id().to_string();
                    let rels = atlas.related(&id);
                    for (r, t) in &rels {
                        println!(
                            "{}  ->  {} ({})",
                            serde_json::to_value(r.relation)
                                .ok()
                                .and_then(|value| value.as_str().map(str::to_string))
                                .unwrap_or_default(),
                            t.id(),
                            strudel_atlas::text::sanitize_text(&t.common().name)
                        );
                    }
                    if rels.is_empty() {
                        println!("no related entities");
                    }
                }
                None => return Err(format!("entity not found: {entity}")),
            }
            Ok(())
        }
        Commands::Examples { query } => {
            let res = atlas.search(query, &SearchFilters::default(), 20);
            for r in &res {
                if let Some(e) = atlas.get(&r.entity_id) {
                    let v = serde_json::to_value(e).map_err(|e| e.to_string())?;
                    // print examples if any
                    if let Some(exs) = v.get("examples").and_then(|x| x.as_array()) {
                        for ex in exs {
                            if let Some(code) = ex.get("code").and_then(|x| x.as_str()) {
                                println!("{}", strudel_atlas::text::sanitize_text(code));
                            }
                        }
                    }
                    if let Some(code) = v.get("code").and_then(|x| x.as_str()) {
                        println!("{}", strudel_atlas::text::sanitize_text(code));
                    }
                }
            }
            Ok(())
        }
        Commands::Validate => {
            let report = strudel_atlas::validation::validate_dataset(atlas);
            match cli.format {
                OutputFormat::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?
                ),
                OutputFormat::Compact => println!(
                    "{}",
                    serde_json::to_string(&report).map_err(|error| error.to_string())?
                ),
                OutputFormat::Human => {
                    println!("entities: {}", report.entities);
                    println!("sources: {}", report.sources);
                    println!("errors: {}", report.errors.len());
                    for error in &report.errors {
                        println!("error: {error}");
                    }
                    println!("warnings: {}", report.warnings.len());
                    for warning in &report.warnings {
                        println!("warning: {warning}");
                    }
                }
            }
            if report.is_valid() {
                Ok(())
            } else {
                Err("dataset validation failed".to_string())
            }
        }
        Commands::Export { format } => {
            let all: Vec<_> = atlas.entities().values().collect();
            let text = match format.as_str() {
                "json" => strudel_atlas::export::full_json(&all),
                "compact-json" => strudel_atlas::export::compact_json(&all),
                "markdown" => strudel_atlas::export::markdown(&all),
                "meta" => strudel_atlas::export::dataset_metadata(
                    atlas.manifest(),
                    atlas.len(),
                    atlas.sources().len(),
                ),
                "sources" => strudel_atlas::export::source_catalog(atlas.sources()),
                "live-docs-normalized" => {
                    let root = if atlas.root().as_os_str().is_empty() {
                        Path::new(".")
                    } else {
                        atlas.root()
                    };
                    let source = root.join("sources").join("strudel-docs-current.json");
                    Ok(
                        strudel_atlas::export::live_docs::normalized_live_docs(&source)
                            .map_err(|error| error.to_string())?,
                    )
                }
                _ => return Err(format!("unknown export format: {format}")),
            }
            .map_err(|error| error.to_string())?;
            println!("{text}");
            Ok(())
        }
        Commands::Dataset { sub } => match sub {
            DatasetCmd::Info => {
                let root = if atlas.root().as_os_str().is_empty() {
                    "embedded".to_string()
                } else {
                    atlas.root().display().to_string()
                };
                println!("root: {root}");
                println!("entities: {}", atlas.len());
                println!("sources: {}", atlas.sources().len());
                Ok(())
            }
            DatasetCmd::Stats => {
                println!("entities: {}", atlas.len());
                Ok(())
            }
        },
        Commands::Candidates { sub } => match sub {
            CandidatesCmd::List => {
                let cands = strudel_atlas::ingestion::load_candidates(&cli.root.join("candidates"))
                    .map_err(|e| e.to_string())?;
                println!("{} candidates", cands.len());
                for c in &cands {
                    println!("{}", c.id());
                }
                Ok(())
            }
            CandidatesCmd::Validate => {
                let report = strudel_atlas::ingestion::validate_candidates(
                    &cli.root.join("candidates"),
                    atlas,
                )
                .map_err(|e| e.to_string())?;
                match cli.format {
                    OutputFormat::Json => println!(
                        "{}",
                        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
                    ),
                    OutputFormat::Compact => println!(
                        "{}",
                        serde_json::to_string(&report).map_err(|e| e.to_string())?
                    ),
                    OutputFormat::Human => {
                        println!("candidates: {}", report.candidates);
                        println!("errors: {}", report.errors.len());
                        for error in &report.errors {
                            println!("error: {error}");
                        }
                    }
                }
                Ok(())
            }
            CandidatesCmd::Promote { apply } => {
                let report = strudel_atlas::ingestion::promote_candidates(
                    &cli.root.join("candidates"),
                    &cli.root.join("data"),
                    atlas,
                    *apply,
                )
                .map_err(|e| e.to_string())?;
                match cli.format {
                    OutputFormat::Json => println!(
                        "{}",
                        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
                    ),
                    OutputFormat::Compact => println!(
                        "{}",
                        serde_json::to_string(&report).map_err(|e| e.to_string())?
                    ),
                    OutputFormat::Human => {
                        println!("mode: {}", if *apply { "apply" } else { "dry-run" });
                        println!("candidates: {}", report.candidates);
                        println!("promoted: {}", report.promoted);
                        println!("updated: {}", report.updated);
                        println!("skipped existing: {}", report.skipped_existing);
                        println!(
                            "removed candidate files: {}",
                            report.removed_candidate_files
                        );
                    }
                }
                Ok(())
            }
        },
        Commands::Ingest {
            source,
            source_id,
            out,
            overwrite,
            refresh,
        } => {
            let resolve = |path: &PathBuf| {
                if path.is_absolute() {
                    path.clone()
                } else {
                    cli.root.join(path)
                }
            };
            let source_path = resolve(source);
            let out_path = resolve(out);
            ensure_candidate_out(&cli.root, &out_path)?;
            let result = if *refresh {
                strudel_atlas::ingestion::ingest_live_docs_refresh(&source_path, source_id, atlas)
            } else {
                strudel_atlas::ingestion::ingest_live_docs(&source_path, source_id, atlas)
            }
            .map_err(|error| error.to_string())?;
            let (written, skipped_files) = strudel_atlas::ingestion::write_candidates(
                &result.candidates,
                &out_path,
                *overwrite,
            )
            .map_err(|error| error.to_string())?;
            let report = &result.report;
            match cli.format {
                OutputFormat::Json | OutputFormat::Compact => {
                    let mut value =
                        serde_json::to_value(report).map_err(|error| error.to_string())?;
                    value["written"] = json!(written);
                    value["skipped_files"] = json!(skipped_files);
                    println!(
                        "{}",
                        if matches!(cli.format, OutputFormat::Compact) {
                            serde_json::to_string(&value).map_err(|e| e.to_string())?
                        } else {
                            serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?
                        }
                    );
                }
                OutputFormat::Human => {
                    println!("input entries: {}", report.input_entries);
                    println!("candidates: {}", report.candidates);
                    println!("written: {written}");
                    println!("skipped existing: {}", report.skipped_existing);
                    println!("skipped unsupported: {}", report.skipped_unsupported);
                    println!("skipped files: {skipped_files}");
                    for rejection in &report.rejected {
                        println!("rejected: {rejection}");
                    }
                }
            }
            Ok(())
        }
        Commands::IngestGuides {
            source,
            source_id,
            out,
            overwrite,
        } => {
            let resolve = |path: &PathBuf| {
                if path.is_absolute() {
                    path.clone()
                } else {
                    cli.root.join(path)
                }
            };
            let source_path = resolve(source);
            let out_path = resolve(out);
            ensure_candidate_out(&cli.root, &out_path)?;
            let result = strudel_atlas::ingestion::ingest_guides(&source_path, source_id, atlas)
                .map_err(|error| error.to_string())?;
            let (written, skipped_files) = strudel_atlas::ingestion::write_candidates(
                &result.candidates,
                &out_path,
                *overwrite,
            )
            .map_err(|error| error.to_string())?;
            let report = &result.report;
            match cli.format {
                OutputFormat::Json | OutputFormat::Compact => {
                    let mut value =
                        serde_json::to_value(report).map_err(|error| error.to_string())?;
                    value["written"] = json!(written);
                    value["skipped_files"] = json!(skipped_files);
                    println!(
                        "{}",
                        if matches!(cli.format, OutputFormat::Compact) {
                            serde_json::to_string(&value).map_err(|e| e.to_string())?
                        } else {
                            serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?
                        }
                    );
                }
                OutputFormat::Human => {
                    println!("input pages: {}", report.input_entries);
                    println!("candidates: {}", report.candidates);
                    println!("written: {written}");
                    println!("skipped existing: {}", report.skipped_existing);
                    println!("skipped unsupported: {}", report.skipped_unsupported);
                    println!("skipped files: {skipped_files}");
                    for rejection in &report.rejected {
                        println!("rejected: {rejection}");
                    }
                }
            }
            Ok(())
        }
        Commands::Completions { .. } => Ok(()),
    }
}

// helper trait for match type display
trait MatchTypeExt {
    fn match_type_priority(&self) -> String;
}
impl MatchTypeExt for strudel_atlas::SearchResult {
    fn match_type_priority(&self) -> String {
        serde_json::to_value(self.match_type)
            .ok()
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_else(|| "match".to_string())
    }
}

fn res_to_json(res: &[strudel_atlas::SearchResult]) -> Result<serde_json::Value, String> {
    let items = res
        .iter()
        .map(|r| {
            Ok(json!({
                "entity_id": r.entity_id,
                "name": r.name,
                "entity_type": serde_json::to_value(r.entity_type).map_err(|e| e.to_string())?,
                "description": r.description,
                "match_type": serde_json::to_value(r.match_type).map_err(|e| e.to_string())?,
                "score": r.score,
                "category": r.category,
                "package": r.package,
                "verification": serde_json::to_value(r.verification).map_err(|e| e.to_string())?,
            }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(json!(items))
}
