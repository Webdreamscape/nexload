use std::sync::Arc;
use tauri::AppHandle;
use crate::{
    engines::{http::HttpDownloadEngine, traits::DownloadEngine},
    error::ApplicationError,
    models::{Download, DownloadType},
};
use crate::state::DownloadState;

#[derive(Debug)]
pub struct DownloadService{
    http_engine: HttpDownloadEngine,
    state: Arc<DownloadState>,
}

impl DownloadService {
    pub fn new(state: Arc<DownloadState>, app_handle: AppHandle) -> Result<Self, ApplicationError>{
        Ok(Self{
            http_engine: HttpDownloadEngine::new(state.clone(), app_handle)?,
            state,
        })
    }
    pub async fn create_download(
        &self,
        url: String,
        file_name: String,
        destination: String,
        download_type: DownloadType,
    ) -> Result<Download, ApplicationError> {
        if url.trim().is_empty() {
            return Err(ApplicationError::InvalidUrl(
                "URL cannot be empty".to_string(),
            ));
        }
        let download = Download::new(
            url,
            file_name,
            destination,
            download_type,
        );
        self.state.add_download(download.clone());

        match download.download_type {
            DownloadType::Http | DownloadType::Https => {
                let engine = self.http_engine.clone();
                let task_download = download.clone();
                tokio::spawn(async move {
                    if let Err(err) = engine.download(&task_download).await {
                        eprintln!("download {} failed: {err}", task_download.id);
                    }
                });
            }

            DownloadType::Torrent | DownloadType::Magnet => {
                // Torrent engine will be implemented later
            }
        }
        Ok(download)
    }
}
