use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum SyncError {
    Io(io::Error),
    Config(String),
    Pattern(String),
    Conflict {
        path: PathBuf,
        reason: String,
    },
    Watch(String),
    Permission {
        path: PathBuf,
        operation: String,
    },
    FileSystem {
        path: PathBuf,
        message: String,
    },
    Validation(String),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::Io(err) => write!(f, "I/O error: {}", err),
            SyncError::Config(msg) => write!(f, "Configuration error: {}", msg),
            SyncError::Pattern(msg) => write!(f, "Pattern error: {}", msg),
            SyncError::Conflict { path, reason } => {
                write!(f, "Conflict at '{}': {}", path.display(), reason)
            }
            SyncError::Watch(msg) => write!(f, "Watch error: {}", msg),
            SyncError::Permission { path, operation } => {
                write!(f, "Permission denied for {} on '{}'", operation, path.display())
            }
            SyncError::FileSystem { path, message } => {
                write!(f, "File system error at '{}': {}", path.display(), message)
            }
            SyncError::Validation(msg) => write!(f, "Validation error: {}", msg),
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

pub type Result<T> = std::result::Result<T, SyncError>;

#[derive(Debug, Clone)]
pub struct ErrorContext {
    pub operation: String,
    pub path: Option<PathBuf>,
    pub details: Option<String>,
}

impl ErrorContext {
    pub fn new(operation: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            path: None,
            details: None,
        }
    }

    pub fn with_path(mut self, path: PathBuf) -> Self {
        self.path = Some(path);
        self
    }

    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }
}