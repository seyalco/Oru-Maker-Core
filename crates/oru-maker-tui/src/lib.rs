//! Thin `ratatui` interactive terminal UI over `oru-maker-core`.

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use oru_maker_core::{
    audit_and_prepare_site, inspect_astro_project, pack_astro_project, AstroProjectInfo,
    AuditReport, PackOptions, PackResult,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Terminal;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

struct TuiState {
    project_dir: PathBuf,
    info: Option<AstroProjectInfo>,
    audit: Option<AuditReport>,
    last_pack: Option<PackResult>,
    status_line: String,
    skip_build: bool,
    export_single_html: bool,
}

impl TuiState {
    fn new(project_dir: PathBuf) -> Self {
        let mut state = Self {
            project_dir,
            info: None,
            audit: None,
            last_pack: None,
            status_line: "Ready. Press [c] check/audit, [p] pack .oru, [s] toggle skip-build, [h] toggle single-html, [q] quit.".to_string(),
            skip_build: false,
            export_single_html: false,
        };
        state.refresh_inspect();
        state
    }

    fn refresh_inspect(&mut self) {
        match inspect_astro_project(&self.project_dir) {
            Ok(info) => {
                if !info.has_astro_config && info.dist_exists {
                    self.skip_build = true;
                }
                self.status_line = format!("Loaded project '{}'", info.name);
                self.info = Some(info);
            }
            Err(e) => {
                self.status_line = format!("Inspect error: {e}");
            }
        }
    }

    fn run_audit(&mut self) {
        let Some(info) = &self.info else {
            self.status_line = "No valid project loaded.".to_string();
            return;
        };
        if !info.dist_exists {
            self.status_line = "dist/ does not exist yet. Press [p] to build & pack.".to_string();
            return;
        }
        let stage = std::env::temp_dir().join(format!("oru-tui-audit-{}", std::process::id()));
        match audit_and_prepare_site(&info.root, &info.dist_dir, &stage.join("site"), &[]) {
            Ok(report) => {
                self.status_line = format!(
                    "Audit OK: {} files, {} external origins, {} diagnostics.",
                    report.file_count,
                    report.detected_external_origins.len(),
                    report.diagnostics.len()
                );
                self.audit = Some(report);
            }
            Err(e) => {
                self.status_line = format!("Audit error: {e}");
            }
        }
        let _ = std::fs::remove_dir_all(&stage);
    }

    fn run_pack(&mut self) {
        let Some(info) = &self.info else {
            self.status_line = "No valid project loaded.".to_string();
            return;
        };
        let output_oru = info.root.join("out").join(format!("{}.oru", info.name));
        let single_html_out = self
            .export_single_html
            .then(|| info.root.join("out").join(format!("{}.html", info.name)));

        let opts = PackOptions {
            project_dir: info.root.clone(),
            output_oru,
            skip_build: self.skip_build,
            single_html_out,
            allow_origins: vec![],
            deterministic_timestamp: None,
        };
        match pack_astro_project(&opts) {
            Ok(res) => {
                self.status_line = format!(
                    "Packed {} ({} bytes, sha256={}...)",
                    res.output_oru.display(),
                    res.size_bytes,
                    &res.sha256[..12]
                );
                self.audit = Some(res.audit.clone());
                self.last_pack = Some(res);
            }
            Err(e) => {
                self.status_line = format!("Pack failed: {e}");
            }
        }
    }
}

/// Launches the interactive TUI for `project_dir`.
pub fn run_tui(project_dir: &Path) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut state = TuiState::new(project_dir.to_path_buf());
    let run_res = event_loop(&mut terminal, &mut state);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    run_res
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    state: &mut TuiState,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Length(7),
                    Constraint::Min(8),
                    Constraint::Length(3),
                ])
                .split(f.area());

            let header = Paragraph::new(Line::from(vec![
                Span::styled(
                    " Oru Maker TUI ",
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(format!("  Project: {}", state.project_dir.display())),
            ]))
            .block(Block::default().borders(Borders::ALL));
            f.render_widget(header, chunks[0]);

            let project_lines = if let Some(info) = &state.info {
                vec![
                    Line::from(format!(
                        "Name: {}   Astro config: {}   dist/ ready: {}",
                        info.name, info.has_astro_config, info.dist_exists
                    )),
                    Line::from(format!(
                        "Package manager: {:?}   oru.manifest.json: {}",
                        info.package_manager, info.has_manifest_override
                    )),
                    Line::from(format!(
                        "Options: skip-build={} [s]   single-html={} [h]",
                        state.skip_build, state.export_single_html
                    )),
                    if let Some(pack) = &state.last_pack {
                        Line::styled(
                            format!(
                                "Last .oru: {} ({} entries: {} Deflate, {} STORE) SHA-256: {}...",
                                pack.output_oru.display(),
                                pack.total_entries,
                                pack.deflate_entries,
                                pack.store_entries,
                                &pack.sha256[..16]
                            ),
                            Style::default().fg(Color::Green),
                        )
                    } else {
                        Line::from("Last .oru: (not packed yet)")
                    },
                ]
            } else {
                vec![Line::styled(
                    "Unable to inspect project directory.",
                    Style::default().fg(Color::Red),
                )]
            };

            let summary = Paragraph::new(project_lines)
                .block(Block::default().title(" Project & Packaging ").borders(Borders::ALL))
                .wrap(Wrap { trim: true });
            f.render_widget(summary, chunks[1]);

            let diag_items: Vec<ListItem> = if let Some(audit) = &state.audit {
                if audit.diagnostics.is_empty() {
                    vec![ListItem::new(Span::styled(
                        "No audit warnings or errors. Ready for offline distribution.",
                        Style::default().fg(Color::Green),
                    ))]
                } else {
                    audit
                        .diagnostics
                        .iter()
                        .map(|d| {
                            let color = match d.severity {
                                oru_maker_core::AuditSeverity::Error => Color::Red,
                                oru_maker_core::AuditSeverity::Warning => Color::Yellow,
                                oru_maker_core::AuditSeverity::Info => Color::Cyan,
                            };
                            ListItem::new(Line::styled(
                                format!("[{:?}] {}: {}", d.severity, d.code, d.message),
                                Style::default().fg(color),
                            ))
                        })
                        .collect()
                }
            } else {
                vec![ListItem::new("Press [c] to run offline audit or [p] to package .oru.")]
            };

            let diags = List::new(diag_items)
                .block(Block::default().title(" Offline & Network Audit ").borders(Borders::ALL));
            f.render_widget(diags, chunks[2]);

            let footer = Paragraph::new(format!(
                " {}  |  [c] Check  [p] Pack  [s] Skip-Build  [h] Single-HTML  [q] Quit",
                state.status_line
            ))
            .block(Block::default().borders(Borders::ALL));
            f.render_widget(footer, chunks[3]);
        })?;

        if event::poll(Duration::from_millis(120))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('c') => state.run_audit(),
                    KeyCode::Char('p') => state.run_pack(),
                    KeyCode::Char('s') => state.skip_build = !state.skip_build,
                    KeyCode::Char('h') => state.export_single_html = !state.export_single_html,
                    KeyCode::Char('r') => state.refresh_inspect(),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}
