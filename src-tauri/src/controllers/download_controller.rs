use std::sync::Arc;
use tauri::AppHandle;
use crate::{
    error::ApplicationError,
    models::{Download, DownloadType},
    services::DownloadService,
};
use crate::state::DownloadState;

#[derive(Debug)]
pub struct DownloadController {
    service: DownloadService,
}

impl DownloadController {
    pub fn new(
        state: Arc<DownloadState>,
        app_handle: AppHandle,
    ) -> Result<Self, ApplicationError> {
        Ok(Self {
            service: DownloadService::new(state, app_handle)?,
        })
    }
    pub async fn create_download(
        &self,
        url: String,
        file_name: String,
        destination: String,
        download_type: DownloadType,
    ) -> Result<Download, ApplicationError> {
        self.service
            .create_download(url, file_name, destination, download_type)
            .await
    }
}
