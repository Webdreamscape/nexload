use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;

use crate::models::{Download, DownloadStatus};

#[derive(Debug, Default)]
pub struct DownloadState {
    pub downloads: Mutex<HashMap<Uuid, Download>>,
}

impl DownloadState {
    pub fn new() -> Self {
        Self {
            downloads: Mutex::new(HashMap::new()),
        }
    }

    pub fn add_download(&self, download: Download) {
        let mut downloads = self.downloads.lock().unwrap();
        downloads.insert(download.id, download);
    }

    pub fn get_all_downloads(&self) -> Vec<Download> {
        let downloads = self.downloads.lock().unwrap();
        downloads.values().cloned().collect()
    }

    pub fn get_download(&self, id: Uuid) -> Option<Download> {
        let downloads = self.downloads.lock().unwrap();
        downloads.get(&id).cloned()
    }

    pub fn update_status(&self, id: Uuid, status: DownloadStatus) -> Option<Download> {
        let mut downloads = self.downloads.lock().unwrap();
        if let Some(download) = downloads.get_mut(&id) {
            download.status = status;
            Some(download.clone())
        } else {
            None
        }
    }

    pub fn remove_download(&self, id: Uuid) -> Option<Download> {
        let mut downloads = self.downloads.lock().unwrap();
        downloads.remove(&id)
    }

    pub fn update_progress(
        &self,
        id: Uuid,
        downloaded_size:u64,
        total_size:u64,
        speed:u64,
    ) -> Option<Download> {
        let mut downloads = self.downloads.lock().unwrap();
        if let Some (download) = downloads.get_mut(&id){
            download.downloaded_size = downloaded_size;
            download.total_size = total_size;
            download.speed = speed;

            Some(download.clone())
        }else {
            None
        }
    }
}
