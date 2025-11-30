use std::fmt;
use std::io;
use std::path::PathBuf;

/// Main error type for the file synchronization orchestrator
#[derive(Debug)]
pub enum SyncError {
    /// I/O operation failed
    Io(io::Error),
    /// Configuration is invalid
    Config(String),
    /// Pattern matching failed
    Pattern(String),
    /// File conflict could not be resolved
    Conflict(ConflictError),
    /// File watching failed
    Watcher(String),
    /// Compression/decompression failed
    Compression(String),
    /// Recovery operation failed
    Recovery(String),
    /// Validation failed
    Validation(ValidationError),
    /// Path does not exist or is inaccessible
    PathNotFound(PathBuf),
    /// Permission denied
    PermissionDenied(PathBuf),
    /// Operation was cancelled
    Cancelled,
    /// Generic error with custom message
    Other(String),
}

/// Specific conflict-related errors
#[derive(Debug)]
pub enum ConflictError {
    /// Multiple files have the same name but different content
    ContentMismatch { path: PathBuf, source_hash: String, target_hash: String },
    /// File timestamps are identical but content differs
    TimestampConflict(PathBuf),
    /// Conflicting file permissions
    PermissionConflict(PathBuf),
    /// Directory vs file conflict
    TypeConflict { path: PathBuf, source_type: String, target_type: String },
    /// Unresolvable conflict with current strategy
    UnresolvableConflict(PathBuf),
}

/// Validation-specific errors
#[derive(Debug)]
pub enum ValidationError {
    /// File checksum mismatch
    ChecksumMismatch { path: PathBuf, expected: String, actual: String },
    /// File size mismatch
    SizeMismatch { path: PathBuf, expected: u64, actual: u64 },
    /// Invalid file format or encoding
    InvalidFormat(PathBuf),
    /// File is corrupted
    Corrupted(PathBuf),
    /// Metadata validation failed
    MetadataError(PathBuf),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::Io(err) => write!(f, "I/O error: {}", err),
            SyncError::Config(msg) => write!(f, "Configuration error: {}", msg),
            SyncError::Pattern(msg) => write!(f, "Pattern matching error: {}", msg),
            SyncError::Conflict(err) => write!(f, "Conflict error: {}", err),
            SyncError::Watcher(msg) => write!(f, "File watching error: {}", msg),
            SyncError::Compression(msg) => write!(f, "Compression error: {}", msg),
            SyncError::Recovery(msg) => write!(f, "Recovery error: {}", msg),
            SyncError::Validation(err) => write!(f, "Validation error: {}", err),
            SyncError::PathNotFound(path) => write!(f, "Path not found: {}", path.display()),
            SyncError::PermissionDenied(path) => write!(f, "Permission denied: {}", path.display()),
            SyncError::Cancelled => write!(f, "Operation was cancelled"),
            SyncError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl fmt::Display for ConflictError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConflictError::ContentMismatch { path, source_hash, target_hash } => {
                write!(f, "Content mismatch at {}: source={}, target={}", 
                       path.display(), source_hash, target_hash)
            },
            ConflictError::TimestampConflict(path) => {
                write!(f, "Timestamp conflict at {}", path.display())
            },
            ConflictError::PermissionConflict(path) => {
                write!(f, "Permission conflict at {}", path.display())
            },
            ConflictError::TypeConflict { path, source_type, target_type } => {
                write!(f, "Type conflict at {}: source={}, target={}", 
                       path.display(), source_type, target_type)
            },
            ConflictError::UnresolvableConflict(path) => {
                write!(f, "Unresolvable conflict at {}", path.display())
            },
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::ChecksumMismatch { path, expected, actual } => {
                write!(f, "Checksum mismatch at {}: expected={}, actual={}", 
                       path.display(), expected, actual)
            },
            ValidationError::SizeMismatch { path, expected, actual } => {
                write!(f, "Size mismatch at {}: expected={}, actual={}", 
                       path.display(), expected, actual)
            },
            ValidationError::InvalidFormat(path) => {
                write!(f, "Invalid format: {}", path.display())
            },
            ValidationError::Corrupted(path) => {
                write!(f, "File corrupted: {}", path.display())
            },
            ValidationError::MetadataError(path) => {
                write!(f, "Metadata error: {}", path.display())
            },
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

impl std::error::Error for ConflictError {}
impl std::error::Error for ValidationError {}

// Convenient conversion from common error types
impl From<io::Error> for SyncError {
    fn from(err: io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::NotFound => {
                SyncError::PathNotFound(PathBuf::from(err.to_string()))
            },
            io::ErrorKind::PermissionDenied => {
                SyncError::PermissionDenied(PathBuf::from(err.to_string()))
            },
            _ => SyncError::Io(err),
        }
    }
}

impl From<ConflictError> for SyncError {
    fn from(err: ConflictError) -> Self {
        SyncError::Conflict(err)
    }
}

impl From<ValidationError> for SyncError {
    fn from(err: ValidationError) -> Self {
        SyncError::Validation(err)
    }
}

/// Result type alias for sync operations
pub type SyncResult<T> = Result<T, SyncError>;

/// Helper functions for creating common errors
impl SyncError {
    /// Create a configuration error
    pub fn config<S: Into<String>>(msg: S) -> Self {
        SyncError::Config(msg.into())
    }
    
    /// Create a pattern error
    pub fn pattern<S: Into<String>>(msg: S) -> Self {
        SyncError::Pattern(msg.into())
    }
    
    /// Create a watcher error
    pub fn watcher<S: Into<String>>(msg: S) -> Self {
        SyncError::Watcher(msg.into())
    }
    
    /// Create a compression error
    pub fn compression<S: Into<String>>(msg: S) -> Self {
        SyncError::Compression(msg.into())
    }
    
    /// Create a recovery error
    pub fn recovery<S: Into<String>>(msg: S) -> Self {
        SyncError::Recovery(msg.into())
    }
    
    /// Create a generic error
    pub fn other<S: Into<String>>(msg: S) -> Self {
        SyncError::Other(msg.into())
    }
    
    /// Check if this error is recoverable
    pub fn is_recoverable(&self) -> bool {
        match self {
            SyncError::Io(_) => true,
            SyncError::Conflict(_) => true,
            SyncError::Watcher(_) => true,
            SyncError::PathNotFound(_) => false,
            SyncError::PermissionDenied(_) => false,
            SyncError::Cancelled => false,
            _ => true,
        }
    }
    
    /// Get the severity level of this error
    pub fn severity(&self) -> ErrorSeverity {
        match self {
            SyncError::Validation(_) => ErrorSeverity::High,
            SyncError::Conflict(_) => ErrorSeverity::Medium,
            SyncError::PermissionDenied(_) => ErrorSeverity::High,
            SyncError::PathNotFound(_) => ErrorSeverity::Medium,
            SyncError::Cancelled => ErrorSeverity::Low,
            _ => ErrorSeverity::Medium,
        }
    }
}

/// Error severity levels for logging and handling decisions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorSeverity {
    /// Low severity - operation can continue
    Low,
    /// Medium severity - may require user attention
    Medium,
    /// High severity - operation should be halted
    High,
}