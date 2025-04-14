use std::fmt;
use std::io;
use std::error::Error;

#[derive(Debug, Clone)]
pub enum SyncError {
    IoError(String),
    ConfigError(String),
    PatternError(String),
    ConflictError(String),
    ValidationError(String),
    FileNotFound(String),
    PermissionDenied(String),
    InvalidPath(String),
    WatchError(String),
    MetadataError(String),
    HistoryError(String),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::IoError(msg) => write!(f, "IO error: {}", msg),
            SyncError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            SyncError::PatternError(msg) => write!(f, "Pattern error: {}", msg),
            SyncError::ConflictError(msg) => write!(f, "Conflict error: {}", msg),
            SyncError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            SyncError::FileNotFound(msg) => write!(f, "File not found: {}", msg),
            SyncError::PermissionDenied(msg) => write!(f, "Permission denied: {}", msg),
            SyncError::InvalidPath(msg) => write!(f, "Invalid path: {}", msg),
            SyncError::WatchError(msg) => write!(f, "Watch error: {}", msg),
            SyncError::MetadataError(msg) => write!(f, "Metadata error: {}", msg),
            SyncError::HistoryError(msg) => write!(f, "History error: {}", msg),
        }
    }
}

impl Error for SyncError {}

impl From<io::Error> for SyncError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => SyncError::FileNotFound(error.to_string()),
            io::ErrorKind::PermissionDenied => SyncError::PermissionDenied(error.to_string()),
            _ => SyncError::IoError(error.to_string()),
        }
    }
}

impl From<serde_json::Error> for SyncError {
    fn from(error: serde_json::Error) -> Self {
        SyncError::ConfigError(format!("JSON serialization error: {}", error))
    }
}

impl From<toml::de::Error> for SyncError {
    fn from(error: toml::de::Error) -> Self {
        SyncError::ConfigError(format!("TOML parsing error: {}", error))
    }
}

impl From<glob::PatternError> for SyncError {
    fn from(error: glob::PatternError) -> Self {
        SyncError::PatternError(format!("Glob pattern error: {}", error))
    }
}

impl SyncError {
    pub fn is_recoverable(&self) -> bool {
        matches!(self, 
            SyncError::FileNotFound(_) |
            SyncError::ConflictError(_) |
            SyncError::ValidationError(_)
        )
    }
    
    pub fn is_permission_error(&self) -> bool {
        matches!(self, SyncError::PermissionDenied(_))
    }
    
    pub fn should_retry(&self) -> bool {
        matches!(self, 
            SyncError::IoError(_) |
            SyncError::WatchError(_)
        )
    }
    
    pub fn error_code(&self) -> u32 {
        match self {
            SyncError::IoError(_) => 1001,
            SyncError::ConfigError(_) => 1002,
            SyncError::PatternError(_) => 1003,
            SyncError::ConflictError(_) => 1004,
            SyncError::ValidationError(_) => 1005,
            SyncError::FileNotFound(_) => 1006,
            SyncError::PermissionDenied(_) => 1007,
            SyncError::InvalidPath(_) => 1008,
            SyncError::WatchError(_) => 1009,
            SyncError::MetadataError(_) => 1010,
            SyncError::HistoryError(_) => 1011,
        }
    }
}

/// Helper function to create a permission denied error with context
pub fn permission_denied(operation: &str, path: &str, underlying_error: &str) -> SyncError {
    SyncError::PermissionDenied(format!(
        "Permission denied during {}: {} ({})", 
        operation, path, underlying_error
    ))
}

/// Helper function to create a file not found error with context
pub fn file_not_found(path: &str, operation: &str) -> SyncError {
    SyncError::FileNotFound(format!(
        "File not found during {}: {}", 
        operation, path
    ))
}

/// Helper function to create an invalid path error
pub fn invalid_path(path: &str, reason: &str) -> SyncError {
    SyncError::InvalidPath(format!(
        "Invalid path '{}': {}", 
        path, reason
    ))
}