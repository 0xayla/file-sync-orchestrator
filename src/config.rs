use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use crate::error::SyncError;
use crate::conflict::ConflictStrategy;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    pub source_dir: PathBuf,
    pub target_dir: PathBuf,
    pub patterns: PatternConfig,
    pub conflict_resolution: ConflictStrategy,
    pub watch_config: WatchConfig,
    pub sync_options: SyncOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternConfig {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub ignore_hidden: bool,
    pub ignore_case: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchConfig {
    pub enabled: bool,
    pub debounce_ms: u64,
    pub recursive: bool,
    pub ignore_metadata_changes: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOptions {
    pub preserve_timestamps: bool,
    pub preserve_permissions: bool,
    pub create_backup: bool,
    pub backup_suffix: String,
    pub dry_run: bool,
    pub parallel_transfers: usize,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            source_dir: PathBuf::from("./source"),
            target_dir: PathBuf::from("./target"),
            patterns: PatternConfig::default(),
            conflict_resolution: ConflictStrategy::Prompt,
            watch_config: WatchConfig::default(),
            sync_options: SyncOptions::default(),
        }
    }
}

impl Default for PatternConfig {
    fn default() -> Self {
        Self {
            include: vec!["*".to_string()],
            exclude: vec![
                "*.tmp".to_string(),
                "*.log".to_string(),
                ".DS_Store".to_string(),
                "Thumbs.db".to_string(),
            ],
            ignore_hidden: true,
            ignore_case: false,
        }
    }
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            debounce_ms: 300,
            recursive: true,
            ignore_metadata_changes: false,
        }
    }
}

impl Default for SyncOptions {
    fn default() -> Self {
        Self {
            preserve_timestamps: true,
            preserve_permissions: true,
            create_backup: false,
            backup_suffix: ".backup".to_string(),
            dry_run: false,
            parallel_transfers: 4,
        }
    }
}

impl SyncConfig {
    pub fn from_file(path: &PathBuf) -> Result<Self, SyncError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| SyncError::Config(format!("Failed to read config file: {}", e)))?;
        
        let config: SyncConfig = toml::from_str(&content)
            .map_err(|e| SyncError::Config(format!("Failed to parse config: {}", e)))?;
        
        config.validate()?;
        Ok(config)
    }
    
    pub fn to_file(&self, path: &PathBuf) -> Result<(), SyncError> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| SyncError::Config(format!("Failed to serialize config: {}", e)))?;
        
        std::fs::write(path, content)
            .map_err(|e| SyncError::Config(format!("Failed to write config file: {}", e)))?;
        
        Ok(())
    }
    
    pub fn validate(&self) -> Result<(), SyncError> {
        // Validate source directory exists
        if !self.source_dir.exists() {
            return Err(SyncError::Config(format!(
                "Source directory does not exist: {:?}", 
                self.source_dir
            )));
        }
        
        if !self.source_dir.is_dir() {
            return Err(SyncError::Config(format!(
                "Source path is not a directory: {:?}", 
                self.source_dir
            )));
        }
        
        // Validate target directory parent exists
        if let Some(parent) = self.target_dir.parent() {
            if !parent.exists() {
                return Err(SyncError::Config(format!(
                    "Target directory parent does not exist: {:?}", 
                    parent
                )));
            }
        }
        
        // Validate source and target are different
        if self.source_dir.canonicalize().ok() == self.target_dir.canonicalize().ok() {
            return Err(SyncError::Config(
                "Source and target directories cannot be the same".to_string()
            ));
        }
        
        // Validate patterns are not empty
        if self.patterns.include.is_empty() {
            return Err(SyncError::Config(
                "Include patterns cannot be empty".to_string()
            ));
        }
        
        // Validate watch debounce is reasonable
        if self.watch_config.debounce_ms > 60000 {
            return Err(SyncError::Config(
                "Watch debounce cannot exceed 60 seconds".to_string()
            ));
        }
        
        // Validate parallel transfers count
        if self.sync_options.parallel_transfers == 0 || self.sync_options.parallel_transfers > 32 {
            return Err(SyncError::Config(
                "Parallel transfers must be between 1 and 32".to_string()
            ));
        }
        
        Ok(())
    }
    
    pub fn debounce_duration(&self) -> Duration {
        Duration::from_millis(self.watch_config.debounce_ms)
    }
    
    pub fn merge_with_defaults(&mut self) {
        let defaults = SyncConfig::default();
        
        if self.patterns.include.is_empty() {
            self.patterns.include = defaults.patterns.include;
        }
        
        if self.patterns.exclude.is_empty() {
            self.patterns.exclude = defaults.patterns.exclude;
        }
        
        if self.sync_options.backup_suffix.is_empty() {
            self.sync_options.backup_suffix = defaults.sync_options.backup_suffix;
        }
    }
}