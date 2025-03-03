use std::fmt;
use std::io;
use std::path::PathBuf;

/// Custom error types for the file sync orchestrator
#[derive(Debug)]
pub enum SyncError {
    /// I/O errors (file operations, permissions, etc.)
    Io {
        source: io::Error,
        path: Option<PathBuf>,
        operation: String,
    },
    /// Configuration-related errors
    Config {
        message: String,
        field: Option<String>,
    },
    /// Pattern matching and filtering errors
    Pattern {
        pattern: String,
        reason: String,
    },
    /// File conflict resolution errors
    Conflict {
        file_path: PathBuf,
        conflict_type: String,
        message: String,
    },
    /// File watching and event handling errors
    Watcher {
        source: Box<dyn std::error::Error + Send + Sync>,
        path: Option<PathBuf>,
    },
    /// Synchronization operation errors
    Sync {
        source_path: PathBuf,
        dest_path: PathBuf,
        operation: String,
        reason: String,
    },
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::Io { source, path, operation } => {
                write!(f, "IO error during {}: {}", operation, source)?;
                if let Some(path) = path {
                    write!(f, " (path: {})", path.display())?;
                }
                Ok(())
            }
            SyncError::Config { message, field } => {
                write!(f, "Configuration error: {}", message)?;
                if let Some(field) = field {
                    write!(f, " (field: {})", field)?;
                }
                Ok(())
            }
            SyncError::Pattern { pattern, reason } => {
                write!(f, "Pattern error for '{}': {}", pattern, reason)
            }
            SyncError::Conflict { file_path, conflict_type, message } => {
                write!(f, "Conflict ({}) in {}: {}", conflict_type, file_path.display(), message)
            }
            SyncError::Watcher { source, path } => {
                write!(f, "Watcher error: {}", source)?;
                if let Some(path) = path {
                    write!(f, " (path: {})", path.display())?;
                }
                Ok(())
            }
            SyncError::Sync { source_path, dest_path, operation, reason } => {
                write!(f, "Sync error during {} from {} to {}: {}", 
                       operation, source_path.display(), dest_path.display(), reason)
            }
        }
    }
}

impl std::error::Error for SyncError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SyncError::Io { source, .. } => Some(source),
            SyncError::Watcher { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}

impl From<io::Error> for SyncError {
    fn from(error: io::Error) -> Self {
        SyncError::Io {
            source: error,
            path: None,
            operation: "unknown".to_string(),
        }
    }
}

/// Result type alias for sync operations
pub type SyncResult<T> = Result<T, SyncError>;

/// Helper trait to add context to errors
pub trait ErrorContext<T> {
    fn with_path_context(self, path: PathBuf, operation: &str) -> SyncResult<T>;
    fn with_sync_context(self, source: PathBuf, dest: PathBuf, operation: &str) -> SyncResult<T>;
}

impl<T> ErrorContext<T> for Result<T, io::Error> {
    fn with_path_context(self, path: PathBuf, operation: &str) -> SyncResult<T> {
        self.map_err(|e| SyncError::Io {
            source: e,
            path: Some(path),
            operation: operation.to_string(),
        })
    }

    fn with_sync_context(self, source: PathBuf, dest: PathBuf, operation: &str) -> SyncResult<T> {
        self.map_err(|e| SyncError::Sync {
            source_path: source,
            dest_path: dest,
            operation: operation.to_string(),
            reason: e.to_string(),
        })
    }
}