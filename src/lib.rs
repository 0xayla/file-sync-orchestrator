//! File Sync Orchestrator
//!
//! An automated file synchronization tool with conflict resolution and selective sync patterns.
//! Provides real-time directory watching, pattern-based file filtering, and intelligent
//! conflict detection and resolution strategies.

pub mod config;
pub mod patterns;
pub mod conflict;
pub mod sync;
pub mod watcher;

// Re-export commonly used types
pub use config::{SyncConfig, SyncDirection};
pub use patterns::{PatternMatcher, FilterPattern};
pub use conflict::{ConflictResolver, ConflictStrategy, ConflictInfo};
pub use sync::{SyncEngine, SyncError, SyncResult};
pub use watcher::{DirectoryWatcher, WatchEvent, WatcherError};

/// Main error type for the file sync orchestrator
#[derive(Debug)]
pub enum OrchestratorError {
    Config(String),
    Sync(SyncError),
    Watcher(WatcherError),
    Io(std::io::Error),
}

impl std::fmt::Display for OrchestratorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrchestratorError::Config(msg) => write!(f, "Configuration error: {}", msg),
            OrchestratorError::Sync(err) => write!(f, "Sync error: {}", err),
            OrchestratorError::Watcher(err) => write!(f, "Watcher error: {}", err),
            OrchestratorError::Io(err) => write!(f, "IO error: {}", err),
        }
    }
}

impl std::error::Error for OrchestratorError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            OrchestratorError::Sync(err) => Some(err),
            OrchestratorError::Watcher(err) => Some(err),
            OrchestratorError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<SyncError> for OrchestratorError {
    fn from(err: SyncError) -> Self {
        OrchestratorError::Sync(err)
    }
}

impl From<WatcherError> for OrchestratorError {
    fn from(err: WatcherError) -> Self {
        OrchestratorError::Watcher(err)
    }
}

impl From<std::io::Error> for OrchestratorError {
    fn from(err: std::io::Error) -> Self {
        OrchestratorError::Io(err)
    }
}