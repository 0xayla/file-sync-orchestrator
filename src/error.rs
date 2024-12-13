use std::fmt;
use std::io;

/// Custom error types for the file sync orchestrator
#[derive(Debug)]
pub enum SyncError {
    /// IO operation failed
    Io(io::Error),
    /// Configuration parsing error
    Config(String),
    /// Pattern compilation error
    Pattern(String),
    /// Conflict resolution error
    Conflict(String),
    /// File watcher error
    Watcher(String),
    /// Sync operation error
    Sync(String),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::Io(err) => write!(f, "IO error: {}", err),
            SyncError::Config(msg) => write!(f, "Configuration error: {}", msg),
            SyncError::Pattern(msg) => write!(f, "Pattern error: {}", msg),
            SyncError::Conflict(msg) => write!(f, "Conflict resolution error: {}", msg),
            SyncError::Watcher(msg) => write!(f, "Watcher error: {}", msg),
            SyncError::Sync(msg) => write!(f, "Sync error: {}", msg),
        }
    }
}

impl std::error::Error for SyncError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SyncError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for SyncError {
    fn from(err: io::Error) -> Self {
        SyncError::Io(err)
    }
}

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, SyncError>;
