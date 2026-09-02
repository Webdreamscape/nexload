use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{DownloadStatus, DownloadType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    pub id: Uuid,
    pub url: String,
    pub file_name: String,
    pub destination: String,
    pub total_size: u64,
    pub downloaded_size: u64,
    pub status: DownloadStatus,
    pub download_type: DownloadType,
    pub speed: u64,
}

impl Download {
    pub fn new(
        url: String,
        file_name: String,
        destination: String,
        download_type: DownloadType,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            url,
            file_name,
            destination,
            total_size: 0,
            downloaded_size: 0,
            status: DownloadStatus::Queued,
            download_type,
            speed: 0,
        }
    }
}
