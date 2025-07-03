//! File Sync Orchestrator
//!
//! A robust file synchronization tool with conflict resolution,
//! pattern-based filtering, and real-time monitoring capabilities.

pub mod config;
pub mod conflict;
pub mod error;
pub mod file_ops;
pub mod history;
pub mod metadata;
pub mod patterns;
pub mod pattern_utils;
pub mod progress;
pub mod recovery;
pub mod sync;
pub mod validation;
pub mod watcher;
pub mod compression;

pub use config::Config;
pub use error::SyncError;
pub use patterns::PatternConfig;
pub use sync::SyncEngine;
pub use watcher::DirectoryWatcher;

/// Result type used throughout the crate
pub type Result<T> = std::result::Result<T, SyncError>;

/// Core synchronization functionality
pub struct FileSyncOrchestrator {
    config: Config,
    sync_engine: SyncEngine,
    watcher: DirectoryWatcher,
}

impl FileSyncOrchestrator {
    /// Create a new orchestrator with the given configuration
    pub fn new(config: Config) -> Result<Self> {
        let sync_engine = SyncEngine::new(&config)?;
        let watcher = DirectoryWatcher::new(&config.source_dir)?;
        
        Ok(Self {
            config,
            sync_engine,
            watcher,
        })
    }

    /// Start the synchronization process
    pub async fn start(&mut self) -> Result<()> {
        // Perform initial sync
        self.sync_engine.sync_all().await?;
        
        // Start watching for changes
        self.watcher.start_watching(move |event| {
            // Handle file system events
            println!("File system event: {:?}", event);
        }).await?;
        
        Ok(())
    }

    /// Stop the orchestrator
    pub fn stop(&mut self) -> Result<()> {
        self.watcher.stop()?;
        Ok(())
    }

    /// Get current configuration
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Update configuration
    pub fn update_config(&mut self, config: Config) -> Result<()> {
        self.config = config;
        self.sync_engine = SyncEngine::new(&self.config)?;
        Ok(())
    }
}