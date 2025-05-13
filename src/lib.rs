//! File Sync Orchestrator Library
//!
//! Automated file synchronization tool with conflict resolution and selective sync patterns.

pub mod config;
pub mod conflict;
pub mod error;
pub mod file_ops;
pub mod history;
pub mod metadata;
pub mod patterns;
pub mod recovery;
pub mod sync;
pub mod validation;
pub mod watcher;

pub use config::Config;
pub use error::{Result, SyncError};
pub use patterns::PatternMatcher;
pub use recovery::{RecoveryConfig, RecoveryManager};
pub use sync::SyncEngine;
pub use watcher::DirectoryWatcher;

/// Current version of the library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the library with logging
pub fn init_logging() -> Result<()> {
    tracing_subscriber::fmt::init();
    Ok(())
}