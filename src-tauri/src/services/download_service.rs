use crate::{
    engines::{http::HttpDownloadEngine, traits::DownloadEngine},
    error::ApplicationError,
    models::{Download, DownloadType},
};

#[derive(Debug)]
pub struct DownloadService{
    http_engine: HttpDownloadEngine
}

impl Default for DownloadService {
    fn default() -> Self {
        Self::new().expect("failed to initialize download service")
    }
}

impl DownloadService {
    pub fn new() -> Result<Self, ApplicationError>{
        Ok(Self{
            http_engine: HttpDownloadEngine::new()?,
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

        match download.download_type {
            DownloadType::Http | DownloadType::Https => {
                self.http_engine.download(&download).await?;
            }

            DownloadType::Torrent | DownloadType::Magnet => {
                // Torrent engine will be implemented later
            }
        }
        Ok(download)
    }
}
