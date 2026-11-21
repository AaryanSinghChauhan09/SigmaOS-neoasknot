//! Error types for the neoasknot component.

/// Errors parsing the link-directory content tree.
#[derive(Debug, thiserror::Error)]
pub enum AsknotError {
    /// YAML-ish content file failed to parse.
    #[error("parse error in {0}: {1}")]
    Parse(String, String),

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
