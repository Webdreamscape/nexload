use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error(" invalid URL: {0}")]
    InvalidUrl(String),
}

impl serde::Serialize for ApplicationError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok , S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}