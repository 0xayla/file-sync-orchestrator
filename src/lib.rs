//! File Sync Orchestrator
//!
//! A comprehensive file synchronization tool with advanced conflict resolution,
//! pattern-based filtering, and real-time directory watching capabilities.

pub mod config;
pub mod conflict;
pub mod error;
pub mod file_ops;
pub mod history;
pub mod metadata;
pub mod patterns;
pub mod sync;
pub mod validation;
pub mod watcher;

use std::path::Path;
use crate::config::SyncConfig;
use crate::error::SyncError;
use crate::sync::SyncEngine;
use crate::validation::{validate_sync_directory, check_circular_sync};

/// Main entry point for file synchronization operations
pub struct FileSyncOrchestrator {
    config: SyncConfig,
    sync_engine: SyncEngine,
}

impl FileSyncOrchestrator {
    /// Creates a new file sync orchestrator with the given configuration
    pub fn new(config: SyncConfig) -> Result<Self, SyncError> {
        // Validate source and destination directories
        validate_sync_directory(&config.source_dir)?;
        validate_sync_directory(&config.destination_dir)?;
        
        // Check for circular synchronization
        check_circular_sync(&config.source_dir, &config.destination_dir)?;
        
        let sync_engine = SyncEngine::new(config.clone())?;
        
        Ok(Self {
            config,
            sync_engine,
        })
    }

    /// Performs a one-time synchronization
    pub fn sync_once(&mut self) -> Result<(), SyncError> {
        self.sync_engine.sync_directories()
    }

    /// Starts continuous synchronization with file watching
    pub fn start_watching(&mut self) -> Result<(), SyncError> {
        // This will be implemented when we add the watcher integration
        todo!("Implement continuous sync with file watching")
    }

    /// Gets the current configuration
    pub fn config(&self) -> &SyncConfig {
        &self.config
    }

    /// Updates the configuration (requires restart for watching mode)
    pub fn update_config(&mut self, new_config: SyncConfig) -> Result<(), SyncError> {
        // Validate new configuration
        validate_sync_directory(&new_config.source_dir)?;
        validate_sync_directory(&new_config.destination_dir)?;
        check_circular_sync(&new_config.source_dir, &new_config.destination_dir)?;
        
        self.config = new_config.clone();
        self.sync_engine = SyncEngine::new(new_config)?;
        
        Ok(())
    }
}