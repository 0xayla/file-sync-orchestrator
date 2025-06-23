//! File Sync Orchestrator
//!
//! A comprehensive file synchronization tool with conflict resolution,
//! pattern-based filtering, and real-time directory watching capabilities.

pub mod config;
pub mod patterns;
pub mod conflict;
pub mod sync;
pub mod watcher;
pub mod error;
pub mod file_ops;
pub mod metadata;
pub mod history;
pub mod validation;
pub mod recovery;
pub mod compression;
pub mod progress;

pub use config::Config;
pub use patterns::{PatternMatcher, SyncPattern};
pub use conflict::{ConflictResolver, ConflictStrategy};
pub use sync::FileSynchronizer;
pub use watcher::DirectoryWatcher;
pub use error::{SyncError, SyncResult};
pub use file_ops::FileOperations;
pub use metadata::FileMetadata;
pub use history::SyncHistory;
pub use validation::FileValidator;
pub use recovery::RecoveryManager;
pub use compression::CompressionManager;
pub use progress::{ProgressTracker, ProgressReporter, ConsoleReporter};

/// Current version of the file sync orchestrator
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the file sync orchestrator with default configuration
pub fn init() -> SyncResult<Config> {
    Config::default_config()
}

/// Create a new file synchronizer with the given configuration
pub fn create_synchronizer(config: Config) -> SyncResult<FileSynchronizer> {
    FileSynchronizer::new(config)
}