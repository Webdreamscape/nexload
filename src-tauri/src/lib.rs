// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod controllers;
mod error;
mod models;
mod services;

use controllers::DownloadController;
use error::ApplicationError;
use models::{Download,DownloadType};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn create_download(
    url: String,
    file_name: String,
    destination: String,
) -> Result<Download, ApplicationError>{
    let download_type = detect_download_type(&url)?;
    let controller = DownloadController::default();
    controller.create_download(
        url,
        file_name,
        destination,
        download_type,
    )
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Other functions
fn detect_download_type(url: &str) -> Result<DownloadType, ApplicationError>{
    let parsed_url = url::Url::parse(url)
        .map_err(|error| ApplicationError::InvalidUrl(error.to_string()))?;
    
    match parsed_url.scheme(){
        "http" => Ok(DownloadType::Http),
        "https" => Ok(DownloadType::Https),
        "magnet" => Ok(DownloadType::Magnet),
        scheme => Err(ApplicationError::InvalidUrl(format!(
            "unsupported URL scheme: {scheme}"
        ))),
    }
}

