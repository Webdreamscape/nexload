use futures_util::StreamExt;
use reqwest::Client;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Emitter};
use tokio::fs;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::{
    engines::traits::DownloadEngine,
    error::ApplicationError,
    models::{Download, DownloadStatus},
    state::DownloadState,
};

const DOWNLOAD_PROGRESS_EVENT: &str = "download-progress";

#[derive(Debug, Clone, serde::Serialize)]
pub struct DownloadProgressPayload {
    pub id: uuid::Uuid,
    pub downloaded_size: u64,
    pub total_size: u64,
    pub speed: u64,
    pub status: DownloadStatus,
}

impl From<&Download> for DownloadProgressPayload {
    fn from(d: &Download) -> Self {
        Self {
            id: d.id,
            downloaded_size: d.downloaded_size,
            total_size: d.total_size,
            speed: d.speed,
            status: d.status.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HttpDownloadEngine {
    client: Client,
    state: Arc<DownloadState>,
    app_handle: AppHandle,
}

impl HttpDownloadEngine {
    pub fn new(state: Arc<DownloadState>, app_handle: AppHandle) -> Result<Self, ApplicationError> {
        let client = Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Nexload/0.1.0")
            .build()
            .map_err(ApplicationError::HttpClient)?;

        Ok(Self { client, state, app_handle })
    }

    fn build_file_path(download: &Download) -> PathBuf {
        PathBuf::from(&download.destination).join(&download.file_name)
    }

    fn emit_progress(&self, download: &Download) {
        let _ = self
            .app_handle
            .emit(DOWNLOAD_PROGRESS_EVENT, DownloadProgressPayload::from(download));
    }
}

#[async_trait::async_trait]
impl DownloadEngine for HttpDownloadEngine {
    async fn download(&self, download: &Download) -> Result<(), ApplicationError> {
        if let Some(updated) = self.state.update_status(download.id, DownloadStatus::Downloading) {
            self.emit_progress(&updated);
        }

        let response = self
            .client
            .get(&download.url)
            .send()
            .await
            .map_err(ApplicationError::Request)?;

        if !response.status().is_success() {
            if let Some(updated) = self.state.update_status(download.id, DownloadStatus::Failed) {
                self.emit_progress(&updated);
            }
            return Err(ApplicationError::HttpStatus(
                response.status().as_u16()
            ));
        }

        let total_size = response.content_length().unwrap_or(0);
        let file_path = Self::build_file_path(download);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(ApplicationError::FileSystem)?;
        }

        let mut file = File::create(&file_path)
            .await
            .map_err(ApplicationError::FileSystem)?;

        let mut stream = response.bytes_stream();
        let mut downloaded_size = 0u64;
        let start = Instant::now();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(ApplicationError::Request)?;
            file.write_all(&chunk)
                .await
                .map_err(ApplicationError::FileSystem)?;

            downloaded_size += chunk.len() as u64;
            let elapsed = start.elapsed().as_secs_f64().max(0.05);
            let speed = (downloaded_size as f64 / elapsed) as u64;

            if let Some(updated) = self.state.update_progress(
                download.id,
                downloaded_size,
                total_size,
                speed,
            ) {
                self.emit_progress(&updated);
            }
        }

        file.flush()
            .await
            .map_err(ApplicationError::FileSystem)?;

        if let Some(updated) = self.state.update_status(download.id, DownloadStatus::Completed) {
            self.emit_progress(&updated);
        }
        Ok(())
    }
}
