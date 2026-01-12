use thiserror::Error;

#[derive(Debug, Error)]
pub enum CliError {
    #[error("invalid mode: {0}")]
    InvalidMode(String),

    #[error("invalid permission mode: {0}")]
    InvalidPermissionMode(String),

    #[error("file or directory exists: {0}")]
    FileExists(String),

    #[error("fail create directory: {0}")]
    FailCreateDirectory(String),
}
