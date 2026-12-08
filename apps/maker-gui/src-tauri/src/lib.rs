use oru_maker_core::{
    feed_update, inspect_astro_project, inspect_oru, pack_astro_project, AstroProjectInfo,
    FeedUpdateOptions, InspectReport, PackOptions, PackResult,
};
use std::path::PathBuf;

#[tauri::command]
fn cmd_inspect_project(project_dir: String) -> Result<AstroProjectInfo, String> {
    inspect_astro_project(&project_dir).map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_pack_project(
    project_dir: String,
    output_oru: String,
    skip_build: bool,
    single_html_out: Option<String>,
    allow_origins: Vec<String>,
) -> Result<PackResult, String> {
    pack_astro_project(&PackOptions {
        project_dir: PathBuf::from(project_dir),
        output_oru: PathBuf::from(output_oru),
        skip_build,
        single_html_out: single_html_out.map(PathBuf::from),
        allow_origins,
        deterministic_timestamp: None,
    })
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_inspect_oru(file_path: String) -> Result<InspectReport, String> {
    inspect_oru(&file_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_update_feed(
    feed_path: String,
    oru_path: String,
    download_url: String,
    changelog: Option<String>,
    force: bool,
) -> Result<oru_format::OruFeed, String> {
    feed_update(&FeedUpdateOptions {
        feed_path: PathBuf::from(feed_path),
        oru_path: PathBuf::from(oru_path),
        download_url,
        changelog,
        force,
    })
    .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            cmd_inspect_project,
            cmd_pack_project,
            cmd_inspect_oru,
            cmd_update_feed
        ])
        .run(tauri::generate_context!())
        .expect("error while running Oru Maker Studio");
}
