use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ImpactError {
    #[error("manifest not found: {0}")]
    ManifestNotFound(PathBuf),

    #[error("failed to parse manifest: {0}")]
    ParseError(#[from] serde_json::Error),

    #[error("model not found: {0}")]
    ModelNotFound(String),
}
