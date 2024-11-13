//! File Sync Orchestrator
//!
//! Automated file synchronization tool with conflict resolution and selective sync patterns.

pub mod config;
pub mod patterns;
pub mod sync;
pub mod watcher;

pub use config::Config;
pub use patterns::PatternFilter;
pub use sync::SyncEngine;
pub use watcher::DirectoryWatcher;

/// Main error type for the file sync orchestrator
#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Pattern error: {0}")]
    Pattern(String),
    
    #[error("Conflict detected: {0}")]
    Conflict(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, SyncError>;
