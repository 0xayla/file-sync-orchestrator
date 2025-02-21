//! File Sync Orchestrator Library
//!
//! A comprehensive file synchronization library with pattern-based filtering,
//! conflict resolution, and real-time directory watching capabilities.

pub mod config;
pub mod conflict;
pub mod error;
pub mod file_ops;
pub mod metadata;
pub mod patterns;
pub mod sync;
pub mod watcher;

// Re-export commonly used types
pub use error::{SyncError, SyncResult};
pub use config::SyncConfig;
pub use patterns::PatternMatcher;
pub use conflict::{ConflictResolution, ConflictResolver};
pub use sync::FileSynchronizer;
pub use watcher::DirectoryWatcher;
pub use metadata::FileMetadata;

/// Main orchestrator for file synchronization operations
pub struct FileSync {
    config: SyncConfig,
    synchronizer: FileSynchronizer,
    watcher: Option<DirectoryWatcher>,
}

impl FileSync {
    /// Create a new FileSync instance with the given configuration
    pub fn new(config: SyncConfig) -> SyncResult<Self> {
        let synchronizer = FileSynchronizer::new(&config)?;
        
        Ok(FileSync {
            config,
            synchronizer,
            watcher: None,
        })
    }

    /// Start watching directories for changes
    pub fn start_watching(&mut self) -> SyncResult<()> {
        let watcher = DirectoryWatcher::new(&self.config)?;
        self.watcher = Some(watcher);
        Ok(())
    }

    /// Stop watching directories
    pub fn stop_watching(&mut self) {
        self.watcher = None;
    }

    /// Perform a manual synchronization
    pub fn sync(&self) -> SyncResult<()> {
        self.synchronizer.sync_all()
    }

    /// Get the current configuration
    pub fn config(&self) -> &SyncConfig {
        &self.config
    }

    /// Update the configuration
    pub fn update_config(&mut self, config: SyncConfig) -> SyncResult<()> {
        // Stop watching if currently active
        let was_watching = self.watcher.is_some();
        self.stop_watching();

        // Create new synchronizer with updated config
        let synchronizer = FileSynchronizer::new(&config)?;
        
        self.config = config;
        self.synchronizer = synchronizer;

        // Restart watching if it was previously active
        if was_watching {
            self.start_watching()?;
        }

        Ok(())
    }

    /// Check if currently watching for file changes
    pub fn is_watching(&self) -> bool {
        self.watcher.is_some()
    }
}