use async_trait::async_trait;

use crate::{error::ApplicationError, models::Download};

#[async_trait]
pub trait DownloadEngine: Send + Sync {
    async fn download(&self, download: &Download) -> Result<(), ApplicationError>;
}
