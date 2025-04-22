use std::fmt;
use std::io;

#[derive(Debug, Clone)]
pub enum SyncError {
    IoError(String),
    ConfigError(String),
    PatternError(String),
    ConflictError(String),
    ValidationError(String),
    WatchError(String),
    ChannelError(String),
    LockError(String),
    InitializationError(String),
    MetadataError(String),
    HistoryError(String),
    ChecksumError(String),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SyncError::IoError(msg) => write!(f, "IO Error: {}", msg),
            SyncError::ConfigError(msg) => write!(f, "Configuration Error: {}", msg),
            SyncError::PatternError(msg) => write!(f, "Pattern Error: {}", msg),
            SyncError::ConflictError(msg) => write!(f, "Conflict Error: {}", msg),
            SyncError::ValidationError(msg) => write!(f, "Validation Error: {}", msg),
            SyncError::WatchError(msg) => write!(f, "Watch Error: {}", msg),
            SyncError::ChannelError(msg) => write!(f, "Channel Error: {}", msg),
            SyncError::LockError(msg) => write!(f, "Lock Error: {}", msg),
            SyncError::InitializationError(msg) => write!(f, "Initialization Error: {}", msg),
            SyncError::MetadataError(msg) => write!(f, "Metadata Error: {}", msg),
            SyncError::HistoryError(msg) => write!(f, "History Error: {}", msg),
            SyncError::ChecksumError(msg) => write!(f, "Checksum Error: {}", msg),
        }
    }
}

impl std::error::Error for SyncError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}

impl From<io::Error> for SyncError {
    fn from(err: io::Error) -> Self {
        SyncError::IoError(err.to_string())
    }
}

impl From<serde_json::Error> for SyncError {
    fn from(err: serde_json::Error) -> Self {
        SyncError::ConfigError(format!("JSON parsing error: {}", err))
    }
}

impl From<toml::de::Error> for SyncError {
    fn from(err: toml::de::Error) -> Self {
        SyncError::ConfigError(format!("TOML parsing error: {}", err))
    }
}

impl From<regex::Error> for SyncError {
    fn from(err: regex::Error) -> Self {
        SyncError::PatternError(format!("Regex error: {}", err))
    }
}

// Result type alias for convenience
pub type SyncResult<T> = Result<T, SyncError>;