use crate::{
    error::ApplicationError,
    models::{Download,DownloadType}
};

#[derive(Debug,Default)]
pub struct DownloadService;

impl DownloadService{
    pub fn create_download(
        &self,
        url: String,
        file_name: String,
        destination: String,
        download_type: DownloadType,
    ) -> Result<Download, ApplicationError>{
        if url.trim().is_empty() {
            return Err(ApplicationError::InvalidUrl(
                "URL cannot be empty".to_string(),
            ));
        }
        Ok(Download::new(
            url,
            file_name,
            destination,
            download_type,
        ))
    }
}

