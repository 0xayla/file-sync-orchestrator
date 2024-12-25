pub mod config;
pub mod patterns;
pub mod conflict;
pub mod sync;
pub mod watcher;
pub mod error;
pub mod file_ops;

// Re-export commonly used types
pub use config::{SyncConfig, SyncDirection};
pub use patterns::{SyncPattern, PatternMatcher};
pub use conflict::{ConflictResolution, ConflictResolver};
pub use error::SyncError;
pub use file_ops::{FileOperation, copy_file, move_file, delete_path};

/// Main orchestrator for file synchronization
pub struct FileSyncOrchestrator {
    config: SyncConfig,
    pattern_matcher: PatternMatcher,
    conflict_resolver: ConflictResolver,
}

impl FileSyncOrchestrator {
    /// Create a new file sync orchestrator with the given configuration
    pub fn new(config: SyncConfig) -> Result<Self, SyncError> {
        let pattern_matcher = PatternMatcher::new(&config.patterns)?;
        let conflict_resolver = ConflictResolver::new(config.conflict_resolution.clone());
        
        Ok(Self {
            config,
            pattern_matcher,
            conflict_resolver,
        })
    }
    
    /// Get reference to the configuration
    pub fn config(&self) -> &SyncConfig {
        &self.config
    }
    
    /// Get reference to the pattern matcher
    pub fn pattern_matcher(&self) -> &PatternMatcher {
        &self.pattern_matcher
    }
    
    /// Get reference to the conflict resolver
    pub fn conflict_resolver(&self) -> &ConflictResolver {
        &self.conflict_resolver
    }
}