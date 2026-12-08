use clap::{Parser, Subcommand, ValueEnum};
use oru_maker_core::{
    audit_and_prepare_site, export_sync_tree, feed_init, feed_update, feed_verify,
    inspect_astro_project, inspect_oru, pack_astro_project, scaffold_template, subscribe_deep_link,
    unpack_oru, FeedInitOptions, FeedUpdateOptions, PackOptions, TemplateKind,
};
use serde::Serialize;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "oru-maker",
    version,
    about = "Turn any Astro static project into a stream-ready .oru interactive book, standalone HTML export, and static subscription feed."
)]
struct Cli {
    /// Emit machine-readable JSON output for CI pipelines and AI agents.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, ValueEnum)]
enum CliTemplate {
    Course,
    Novel,
    Wiki,
}

impl From<CliTemplate> for TemplateKind {
    fn from(value: CliTemplate) -> Self {
        match value {
            CliTemplate::Course => TemplateKind::Course,
            CliTemplate::Novel => TemplateKind::Novel,
            CliTemplate::Wiki => TemplateKind::Wiki,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold a bilingual (Persian RTL + English LTR) interactive Astro starter project.
    Init {
        /// Target directory to create.
        dir: PathBuf,
        /// Starter template style.
        #[arg(long, value_enum, default_value = "course")]
        template: CliTemplate,
    },
    /// Inspect and audit an Astro project's dist/ output for offline portability and external embeds.
    Check {
        /// Project directory (defaults to current directory).
        #[arg(default_value = ".")]
        project: PathBuf,
        /// Additional approved https:// embed origins.
        #[arg(long = "allow-origin")]
        allow_origins: Vec<String>,
    },
    /// Build (unless --skip-build) and package an Astro project into a deterministic .oru archive.
    Pack {
        /// Astro project or static site directory.
        #[arg(default_value = ".")]
        project: PathBuf,
        /// Output .oru file path.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Skip running `<pm> run build` and package existing dist/ directly.
        #[arg(long)]
        skip_build: bool,
        /// Also export a standalone single-file HTML handout.
        #[arg(long)]
        single_html: Option<PathBuf>,
        /// Approve external https:// embed origins (e.g. https://www.youtube-nocookie.com).
        #[arg(long = "allow-origin")]
        allow_origins: Vec<String>,
        /// Override published_at timestamp (RFC 3339 UTC) for deterministic CI builds.
        #[arg(long)]
        timestamp: Option<String>,
        /// Also export content-addressed delta sync tree (`oru-sync.json` + `objects/`).
        #[arg(long)]
        sync_dir: Option<PathBuf>,
    },
    /// Inspect an existing .oru archive (manifest, Deflate/STORE stats, SHA-256).
    Inspect {
        /// Path to .oru archive.
        file: PathBuf,
    },
    /// Safely extract an .oru archive into a directory.
    Unpack {
        /// Path to .oru archive.
        file: PathBuf,
        /// Destination directory.
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Manage static oru-feed.json subscription manifests.
    Feed {
        #[command(subcommand)]
        action: FeedCommands,
    },
    /// Launch the interactive terminal UI dashboard.
    Tui {
        /// Astro project directory (defaults to current directory).
        #[arg(default_value = ".")]
        project: PathBuf,
    },
}

#[derive(Subcommand)]
enum FeedCommands {
    /// Initialize a new empty oru-feed.json file.
    Init {
        #[arg(short, long, default_value = "oru-feed.json")]
        output: PathBuf,
        #[arg(long)]
        feed_id: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        author: Option<String>,
        #[arg(long)]
        language: Option<String>,
        #[arg(long)]
        dir: Option<String>,
        #[arg(long)]
        cover_url: Option<String>,
    },
    /// Add or upgrade an .oru release inside oru-feed.json (auto-computes SHA-256 & byte size).
    Update {
        #[arg(long, default_value = "oru-feed.json")]
        feed: PathBuf,
        /// Path to built .oru archive.
        oru: PathBuf,
        /// Public or private HTTPS download URL where this .oru will be hosted.
        #[arg(long)]
        download_url: String,
        /// Optional release changelog note.
        #[arg(long)]
        changelog: Option<String>,
        /// Allow overwriting an existing edition with a different SHA-256.
        #[arg(long)]
        force: bool,
        /// Optional public URL to `oru-sync.json` for content-addressed delta sync.
        #[arg(long)]
        sync_manifest_url: Option<String>,
        /// Optional local directory where `oru-sync.json` + `objects/` will be exported and hashed.
        #[arg(long)]
        sync_dir: Option<PathBuf>,
    },
    /// Validate oru-feed.json schema and optionally verify local .oru artifacts against SHA-256.
    Verify {
        #[arg(default_value = "oru-feed.json")]
        feed: PathBuf,
        #[arg(long)]
        artifacts_dir: Option<PathBuf>,
    },
    /// Generate an oru://subscribe?url=... deep link for sharing.
    Link {
        /// Hosted URL of oru-feed.json.
        feed_url: String,
    },
}

#[derive(Serialize)]
struct SimpleStatus {
    ok: bool,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::Init { dir, template } => {
            scaffold_template(&dir, template.into()).map_err(|e| e.to_string())?;
            if cli.json {
                print_json(&SimpleStatus {
                    ok: true,
                    message: "Scaffolded Oru Astro starter project".into(),
                    path: Some(dir),
                    value: None,
                })?;
            } else {
                println!("Created Oru Astro starter in {}", dir.display());
                println!("Next steps:\n  cd {}\n  npm install && npm run build\n  oru-maker pack .", dir.display());
            }
        }
        Commands::Check {
            project,
            allow_origins,
        } => {
            let info = inspect_astro_project(&project).map_err(|e| e.to_string())?;
            if !info.dist_exists {
                return Err(format!(
                    "dist directory '{}' not found; run Astro build first or use `oru-maker pack`",
                    info.dist_dir.display()
                ));
            }
            let stage = std::env::temp_dir().join(format!("oru-check-{}", std::process::id()));
            let report = audit_and_prepare_site(
                &info.root,
                &info.dist_dir,
                &stage.join("site"),
                &allow_origins,
            )
            .map_err(|e| e.to_string());
            let _ = std::fs::remove_dir_all(&stage);
            let report = report?;

            if cli.json {
                print_json(&report)?;
            } else {
                println!(
                    "Audit OK: {} ({}) — {} files, {} locales, {} diagnostics",
                    report.manifest.title,
                    report.manifest.id,
                    report.file_count,
                    report.manifest.locales.len(),
                    report.diagnostics.len()
                );
                for d in &report.diagnostics {
                    println!("  [{:?}] {}: {}", d.severity, d.code, d.message);
                }
            }
        }
        Commands::Pack {
            project,
            output,
            skip_build,
            single_html,
            allow_origins,
            timestamp,
            sync_dir,
        } => {
            let info = inspect_astro_project(&project).map_err(|e| e.to_string())?;
            let output_oru =
                output.unwrap_or_else(|| info.root.join(format!("{}.oru", info.name)));
            let opts = PackOptions {
                project_dir: project,
                output_oru,
                skip_build,
                single_html_out: single_html,
                allow_origins,
                deterministic_timestamp: timestamp,
            };
            let res = pack_astro_project(&opts).map_err(|e| e.to_string())?;
            let sync_report = if let Some(sdir) = sync_dir {
                Some(export_sync_tree(&res.output_oru, &sdir).map_err(|e| e.to_string())?)
            } else {
                None
            };
            if cli.json {
                print_json(&serde_json::json!({
                    "pack": res,
                    "sync": sync_report,
                }))?;
            } else {
                println!("Packed: {}", res.output_oru.display());
                println!("  ID:          {}", res.audit.manifest.id);
                println!("  Edition:     {}", res.audit.manifest.edition);
                println!("  Size:        {} bytes", res.size_bytes);
                println!(
                    "  Entries:     {} ({} Deflate, {} STORE)",
                    res.total_entries, res.deflate_entries, res.store_entries
                );
                println!("  SHA-256:     {}", res.sha256);
                if let Some(html) = &res.single_html {
                    println!(
                        "  Single-HTML: {} ({} bytes, {} inlined assets)",
                        html.output_html.display(),
                        html.size_bytes,
                        html.inlined_assets
                    );
                }
                if let Some(sr) = &sync_report {
                    println!(
                        "  Delta Sync:  {} ({} new / {} reused objects, {} new bytes)",
                        sr.sync_manifest_path.display(),
                        sr.new_objects,
                        sr.reused_objects,
                        sr.new_bytes
                    );
                }
            }
        }
        Commands::Inspect { file } => {
            let report = inspect_oru(&file).map_err(|e| e.to_string())?;
            if cli.json {
                print_json(&report)?;
            } else {
                println!("Archive:  {}", report.file.display());
                println!("Title:    {}", report.manifest.title);
                println!("ID:       {}", report.manifest.id);
                println!("Edition:  {}", report.manifest.edition);
                println!("Entry:    {}", report.manifest.entry);
                println!("Locales:  {}", report.manifest.locales.len());
                println!(
                    "Entries:  {} ({} Deflate, {} STORE)",
                    report.total_entries, report.deflate_entries, report.store_entries
                );
                println!("Size:     {} bytes", report.size_bytes);
                println!("SHA-256:  {}", report.sha256);
            }
        }
        Commands::Unpack { file, output } => {
            let count = unpack_oru(&file, &output).map_err(|e| e.to_string())?;
            if cli.json {
                print_json(&SimpleStatus {
                    ok: true,
                    message: format!("Extracted {count} entries"),
                    path: Some(output),
                    value: None,
                })?;
            } else {
                println!("Extracted {count} files to {}", output.display());
            }
        }
        Commands::Feed { action } => match action {
            FeedCommands::Init {
                output,
                feed_id,
                title,
                description,
                author,
                language,
                dir,
                cover_url,
            } => {
                let feed = feed_init(&FeedInitOptions {
                    output_path: output.clone(),
                    feed_id,
                    title,
                    description,
                    author_name: author,
                    language,
                    dir,
                    cover_url,
                })
                .map_err(|e| e.to_string())?;
                if cli.json {
                    print_json(&feed)?;
                } else {
                    println!("Initialized subscription feed at {}", output.display());
                }
            }
            FeedCommands::Update {
                feed,
                oru,
                download_url,
                changelog,
                force,
                sync_manifest_url,
                sync_dir,
            } => {
                let sync_manifest_sha256 = if let Some(sdir) = sync_dir {
                    let rep = export_sync_tree(&oru, &sdir).map_err(|e| e.to_string())?;
                    Some(rep.sync_manifest_sha256)
                } else {
                    None
                };
                let updated = feed_update(&FeedUpdateOptions {
                    feed_path: feed.clone(),
                    oru_path: oru,
                    download_url,
                    changelog,
                    force,
                    sync_manifest_url,
                    sync_manifest_sha256,
                })
                .map_err(|e| e.to_string())?;
                if cli.json {
                    print_json(&updated)?;
                } else {
                    println!(
                        "Updated {} ({} item(s))",
                        feed.display(),
                        updated.items.len()
                    );
                }
            }
            FeedCommands::Verify {
                feed,
                artifacts_dir,
            } => {
                let report = feed_verify(&feed, artifacts_dir.as_deref())
                    .map_err(|e| e.to_string())?;
                if cli.json {
                    print_json(&report)?;
                } else if report.valid {
                    println!(
                        "Feed valid: {} items ({} local artifacts SHA-256 verified)",
                        report.item_count, report.verified_local_artifacts
                    );
                } else {
                    for err in &report.errors {
                        eprintln!("  - {err}");
                    }
                    return Err("feed verification failed".to_string());
                }
                if !report.valid {
                    return Err("feed verification failed".to_string());
                }
            }
            FeedCommands::Link { feed_url } => {
                let link = subscribe_deep_link(&feed_url);
                if cli.json {
                    print_json(&SimpleStatus {
                        ok: true,
                        message: "Generated subscription deep link".into(),
                        path: None,
                        value: Some(link),
                    })?;
                } else {
                    println!("{link}");
                }
            }
        },
        Commands::Tui { project } => {
            oru_maker_tui::run_tui(&project).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn print_json<T: Serialize>(value: &T) -> Result<(), String> {
    let out = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(())
}
