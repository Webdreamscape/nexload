
use futures_util::StreamExt;
use reqwest::Client;
use std::path::PathBuf;
use tokio::fs;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::{engines::traits::DownloadEngine, error::ApplicationError, models::Download};
#[derive(Debug, Clone)]
pub struct HttpDownloadEngine {
    client: Client,
}

impl HttpDownloadEngine {
    pub fn new() -> Result<Self, ApplicationError> {
        let client = Client::builder()
            .build()
            .map_err(ApplicationError::HttpClient)?;

        Ok(Self { client })
    }

    fn build_file_path(download: &Download) -> PathBuf {
        PathBuf::from(&download.destination).join(&download.file_name)
    }
}

#[async_trait::async_trait]
impl DownloadEngine for HttpDownloadEngine {
    async fn download(&self, download: &Download) -> Result<(), ApplicationError> {
        let response = self
            .client
            .get(&download.url)
            .send()
            .await
            .map_err(ApplicationError::Request)?;

        if !response.status().is_success() {
            return Err(ApplicationError::HttpStatus(response.status().as_u16()));
        }

        let file_path = Self::build_file_path(download);

        if let Some(patent) = file_path.parent() {
            fs::create_dir_all(patent)
                .await
                .map_err(ApplicationError::FileSystem)?;
        }

        let mut file = File::create(&file_path)
            .await
            .map_err(ApplicationError::FileSystem)?;

        let mut stream = response.bytes_stream();
        while let Some(chuck) = stream.next().await {
            let chuck = chuck.map_err(ApplicationError::Request)?;
            file.write_all(&chuck)
                .await
                .map_err(ApplicationError::FileSystem)?;
        }

        file.flush().await.map_err(ApplicationError::FileSystem)?;
        Ok(())
    }
}
