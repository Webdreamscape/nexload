use crate::{
    error::ApplicationError,
    models::{Download, DownloadType},
    services::DownloadService,
};

#[derive(Debug, Default)]
pub struct DownloadController {
    service: DownloadService,
}

impl DownloadController {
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
