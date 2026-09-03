// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod controllers;
mod engines;
mod error;
mod models;
mod services;
mod state;

use std::sync::Arc;
use controllers::DownloadController;
use error::ApplicationError;
use models::{Download, DownloadStatus, DownloadType};
use state::DownloadState;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
async fn create_download(
    url: String,
    file_name: String,
    destination: String,
    state: State<'_, Arc<DownloadState>>,
    app: tauri::AppHandle,
) -> Result<Download, ApplicationError> {
    let download_type = detect_download_type(&url)?;
    let shared_state = state.inner().clone();
    let controller = DownloadController::new(shared_state, app)?;
    controller
        .create_download(url, file_name, destination, download_type)
        .await
}

#[tauri::command]fn get_downloads(
    state: State<'_, Arc<DownloadState>>,
) -> Vec<Download> {
    state.get_all_downloads()
}

#[tauri::command]
fn get_download(
    id: String,
    state: State<'_, Arc<DownloadState>>,
) -> Result<Download, ApplicationError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|error| {
            ApplicationError::InvalidUrl(format!(
                "Invalid download ID: {error}"
            ))
        })?;

    state
        .get_download(uuid)
        .ok_or_else(|| {
            ApplicationError::InvalidUrl(
                "Download not found".to_string(),
            )
        })
}

#[tauri::command]
fn pause_download(
    id: String,
    state: State<'_, Arc<DownloadState>>,
) -> Result<Download, ApplicationError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|error| {
            ApplicationError::InvalidUrl(format!(
                "Invalid download ID: {error}"
            ))
        })?;

    state
        .update_status(uuid, DownloadStatus::Paused)
        .ok_or_else(|| {
            ApplicationError::InvalidUrl(
                "Download not found".to_string(),
            )
        })
}

#[tauri::command]
fn resume_download(
    id: String,
    state: State<'_, Arc<DownloadState>>,
) -> Result<Download, ApplicationError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|error| {
            ApplicationError::InvalidUrl(format!(
                "Invalid download ID: {error}"
            ))
        })?;

    state
        .update_status(uuid, DownloadStatus::Downloading)
        .ok_or_else(|| {
            ApplicationError::InvalidUrl(
                "Download not found".to_string(),
            )
        })
}

#[tauri::command]
fn cancel_download(
    id: String,
    state: State<'_, Arc<DownloadState>>,
) -> Result<Download, ApplicationError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|error| {
            ApplicationError::InvalidUrl(format!(
                "Invalid download ID: {error}"
            ))
        })?;

    state
        .remove_download(uuid)
        .ok_or_else(|| {
            ApplicationError::InvalidUrl(
                "Download not found".to_string(),
            )
        })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Arc::new(DownloadState::new()))
        .invoke_handler(tauri::generate_handler![
            greet,
            create_download,
            get_downloads,
            get_download,
            pause_download,
            resume_download,
            cancel_download
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Other functions
fn detect_download_type(url: &str) -> Result<DownloadType, ApplicationError> {
    let parsed_url =
        url::Url::parse(url).map_err(|error| ApplicationError::InvalidUrl(error.to_string()))?;

    match parsed_url.scheme() {
        "http" => Ok(DownloadType::Http),
        "https" => Ok(DownloadType::Https),
        "magnet" => Ok(DownloadType::Magnet),
        scheme => Err(ApplicationError::InvalidUrl(format!(
            "unsupported URL scheme: {scheme}"
        ))),
    }
}
