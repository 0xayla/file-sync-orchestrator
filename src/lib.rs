//! File Sync Orchestrator
//! 
//! A comprehensive file synchronization tool with advanced conflict resolution,
//! pattern-based filtering, and real-time monitoring capabilities.

pub mod config;
pub mod conflict;
pub mod error;
pub mod file_ops;
pub mod history;
pub mod metadata;
pub mod patterns;
pub mod sync;
pub mod watcher;

pub use config::SyncConfig;
pub use conflict::{ConflictResolver, ConflictStrategy};
pub use error::{SyncError, SyncResult};
pub use file_ops::FileOperations;
pub use history::{SyncHistory, SyncOperation, HistoryEntry};
pub use metadata::FileMetadata;
pub use patterns::PatternMatcher;
pub use sync::SyncEngine;
pub use watcher::DirectoryWatcher;

/// Initialize the file sync orchestrator with default configuration
pub fn init() -> SyncResult<SyncEngine> {
    let config = SyncConfig::default();
    SyncEngine::new(config)
}

/// Initialize the file sync orchestrator with custom configuration
pub fn init_with_config(config: SyncConfig) -> SyncResult<SyncEngine> {
    SyncEngine::new(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init() {
        let result = init();
        assert!(result.is_ok());
    }

    #[test]
    fn test_init_with_config() {
        let config = SyncConfig::default();
        let result = init_with_config(config);
        assert!(result.is_ok());
    }
}