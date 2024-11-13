//! Configuration management for file sync orchestrator

use crate::{Result, SyncError, PatternFilter};
use std::path::PathBuf;

/// Conflict resolution strategies
#[derive(Debug, Clone, PartialEq)]
pub enum ConflictStrategy {
    /// Keep the newer file based on modification time
    KeepNewer,
    /// Keep the larger file
    KeepLarger,
    /// Always keep source file
    KeepSource,
    /// Always keep destination file
    KeepDestination,
    /// Prompt user for resolution
    Prompt,
    /// Create backup and keep both files
    CreateBackup,
}

/// Main configuration for the sync orchestrator
#[derive(Debug, Clone)]
pub struct Config {
    /// Source directory to sync from
    pub source_dir: PathBuf,
    /// Target directory to sync to
    pub target_dir: PathBuf,
    /// Pattern filter for selective sync
    pub filter: PatternFilter,
    /// Strategy for handling conflicts
    pub conflict_strategy: ConflictStrategy,
    /// Enable real-time directory watching
    pub watch_enabled: bool,
    /// Sync interval in seconds (when watching is disabled)
    pub sync_interval: u64,
    /// Enable dry-run mode (don't actually sync files)
    pub dry_run: bool,
}

impl Config {
    /// Create a new configuration with default values
    pub fn new<S: Into<PathBuf>, T: Into<PathBuf>>(source: S, target: T) -> Self {
        Self {
            source_dir: source.into(),
            target_dir: target.into(),
            filter: PatternFilter::default(),
            conflict_strategy: ConflictStrategy::KeepNewer,
            watch_enabled: true,
            sync_interval: 300, // 5 minutes
            dry_run: false,
        }
    }
    
    /// Set the pattern filter
    pub fn with_filter(mut self, filter: PatternFilter) -> Self {
        self.filter = filter;
        self
    }
    
    /// Set the conflict resolution strategy
    pub fn with_conflict_strategy(mut self, strategy: ConflictStrategy) -> Self {
        self.conflict_strategy = strategy;
        self
    }
    
    /// Enable or disable directory watching
    pub fn with_watching(mut self, enabled: bool) -> Self {
        self.watch_enabled = enabled;
        self
    }
    
    /// Set sync interval for non-watching mode
    pub fn with_sync_interval(mut self, interval: u64) -> Self {
        self.sync_interval = interval;
        self
    }
    
    /// Enable dry-run mode
    pub fn with_dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }
    
    /// Validate the configuration
    pub fn validate(&self) -> Result<()> {
        if !self.source_dir.exists() {
            return Err(SyncError::Config(
                format!("Source directory does not exist: {:?}", self.source_dir)
            ));
        }
        
        if !self.source_dir.is_dir() {
            return Err(SyncError::Config(
                format!("Source path is not a directory: {:?}", self.source_dir)
            ));
        }
        
        Ok(())
    }
}
