use std::fmt;
use std::io;
use std::path::PathBuf;

/// Custom result type for file sync operations
pub type SyncResult<T> = Result<T, SyncError>;

/// Comprehensive error types for file synchronization operations
#[derive(Debug)]
pub enum SyncError {
    /// IO operation failed
    Io(io::Error),
    /// Configuration error
    Config(String),
    /// Pattern matching error
    Pattern(String),
    /// Conflict resolution error
    Conflict {
        path: PathBuf,
        reason: String,
    },
    /// File operation error
    FileOp {
        path: PathBuf,
        operation: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// Watcher error
    Watcher(String),
    /// Metadata error
    Metadata {
        path: PathBuf,
        reason: String,
    },
    /// Permission denied
    PermissionDenied(PathBuf),
    /// Path does not exist
    PathNotFound(PathBuf),
    /// Invalid sync state
    InvalidState(String),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::Io(err) => write!(f, "IO error: {}", err),
            SyncError::Config(msg) => write!(f, "Configuration error: {}", msg),
            SyncError::Pattern(msg) => write!(f, "Pattern error: {}", msg),
            SyncError::Conflict { path, reason } => {
                write!(f, "Conflict at {}: {}", path.display(), reason)
            }
            SyncError::FileOp { path, operation, source } => {
                write!(f, "File operation '{}' failed at {}: {}", operation, path.display(), source)
            }
            SyncError::Watcher(msg) => write!(f, "Watcher error: {}", msg),
            SyncError::Metadata { path, reason } => {
                write!(f, "Metadata error at {}: {}", path.display(), reason)
            }
            SyncError::PermissionDenied(path) => {
                write!(f, "Permission denied: {}", path.display())
            }
            SyncError::PathNotFound(path) => {
                write!(f, "Path not found: {}", path.display())
            }
            SyncError::InvalidState(msg) => write!(f, "Invalid state: {}", msg),
        }
    }
}

impl std::error::Error for SyncError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SyncError::Io(err) => Some(err),
            SyncError::FileOp { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}

impl From<io::Error> for SyncError {
    fn from(err: io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::PermissionDenied => {
                // Try to extract path from error if available
                SyncError::Io(err)
            }
            io::ErrorKind::NotFound => SyncError::Io(err),
            _ => SyncError::Io(err),
        }
    }
}

/// Helper functions for creating specific error types
impl SyncError {
    pub fn config<S: Into<String>>(msg: S) -> Self {
        SyncError::Config(msg.into())
    }

    pub fn pattern<S: Into<String>>(msg: S) -> Self {
        SyncError::Pattern(msg.into())
    }

    pub fn conflict<P: Into<PathBuf>, S: Into<String>>(path: P, reason: S) -> Self {
        SyncError::Conflict {
            path: path.into(),
            reason: reason.into(),
        }
    }

    pub fn file_op<P: Into<PathBuf>, S: Into<String>, E>(
        path: P,
        operation: S,
        source: E,
    ) -> Self
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        SyncError::FileOp {
            path: path.into(),
            operation: operation.into(),
            source: Box::new(source),
        }
    }

    pub fn watcher<S: Into<String>>(msg: S) -> Self {
        SyncError::Watcher(msg.into())
    }

    pub fn metadata<P: Into<PathBuf>, S: Into<String>>(path: P, reason: S) -> Self {
        SyncError::Metadata {
            path: path.into(),
            reason: reason.into(),
        }
    }

    pub fn permission_denied<P: Into<PathBuf>>(path: P) -> Self {
        SyncError::PermissionDenied(path.into())
    }

    pub fn path_not_found<P: Into<PathBuf>>(path: P) -> Self {
        SyncError::PathNotFound(path.into())
    }

    pub fn invalid_state<S: Into<String>>(msg: S) -> Self {
        SyncError::InvalidState(msg.into())
    }
}