pub mod config;
pub mod patterns;
pub mod conflict;
pub mod sync;

pub use config::SyncConfig;
pub use patterns::{PatternMatcher, SyncPattern};
pub use conflict::{ConflictResolver, ConflictResolution, FileConflict};
pub use sync::{FileSynchronizer, SyncPair, SyncOperation};

#[derive(Debug)]
pub struct FileSyncOrchestrator {
    config: SyncConfig,
    synchronizer: FileSynchronizer,
}

impl FileSyncOrchestrator {
    pub fn new(config: SyncConfig) -> Self {
        let pattern_matcher = PatternMatcher::from_patterns(&config.include_patterns, &config.exclude_patterns);
        let conflict_resolver = ConflictResolver::new(config.default_conflict_resolution.clone());
        let synchronizer = FileSynchronizer::new(pattern_matcher, conflict_resolver);
        
        Self {
            config,
            synchronizer,
        }
    }

    pub fn start_sync(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("Starting file synchronization...");
        
        // Add configured sync pairs
        for pair in &self.config.sync_pairs {
            self.synchronizer.add_sync_pair(pair.local.clone(), pair.remote.clone());
        }
        
        // Scan for changes
        self.synchronizer.scan_for_changes()?;
        
        // Execute synchronization
        let operations_count = self.synchronizer.execute_sync()?;
        println!("Completed {} sync operations", operations_count);
        
        Ok(())
    }

    pub fn get_config(&self) -> &SyncConfig {
        &self.config
    }
}