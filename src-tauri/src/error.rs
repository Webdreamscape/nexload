use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error("invalid URL: {0}")]
    InvalidUrl(String),

    #[error("failed to build HTTP client: {0}")]
    HttpClient(reqwest::Error),

    #[error("HTTP request failed: {0}")]
    Request(reqwest::Error),

    #[error("HTTP request failed with status: {0}")]
    HttpStatus(u16),

    #[error("filesystem operation error: {0}")]
    FileSystem(#[source] std::io::Error),
}

impl serde::Serialize for ApplicationError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
