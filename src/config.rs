use crate::error::SyncError;
use crate::patterns::FilterPattern;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    pub source_dir: PathBuf,
    pub target_dir: PathBuf,
    pub patterns: Vec<FilterPattern>,
    pub conflict_strategy: ConflictStrategy,
    pub watch_enabled: bool,
    pub sync_interval: Option<u64>,
    pub max_file_size: Option<u64>,
    pub excluded_extensions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictStrategy {
    Skip,
    Overwrite,
    Prompt,
    Backup,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            source_dir: PathBuf::from("./source"),
            target_dir: PathBuf::from("./target"),
            patterns: vec![FilterPattern::include("**/*")],
            conflict_strategy: ConflictStrategy::Skip,
            watch_enabled: true,
            sync_interval: Some(30),
            max_file_size: Some(100 * 1024 * 1024), // 100MB
            excluded_extensions: vec!["tmp".to_string(), "lock".to_string()],
        }
    }
}

impl SyncConfig {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, SyncError> {
        let content = fs::read_to_string(path)
            .map_err(|e| SyncError::ConfigError(format!("Failed to read config file: {}", e)))?;
        
        let mut config: SyncConfig = toml::from_str(&content)
            .map_err(|e| SyncError::ConfigError(format!("Invalid TOML format: {}", e)))?;
        
        config.apply_env_overrides();
        config.validate()?;
        
        Ok(config)
    }
    
    pub fn from_env() -> Result<Self, SyncError> {
        let mut config = Self::default();
        config.apply_env_overrides();
        config.validate()?;
        Ok(config)
    }
    
    fn apply_env_overrides(&mut self) {
        if let Ok(source) = env::var("SYNC_SOURCE_DIR") {
            self.source_dir = PathBuf::from(source);
        }
        
        if let Ok(target) = env::var("SYNC_TARGET_DIR") {
            self.target_dir = PathBuf::from(target);
        }
        
        if let Ok(strategy) = env::var("SYNC_CONFLICT_STRATEGY") {
            match strategy.to_lowercase().as_str() {
                "skip" => self.conflict_strategy = ConflictStrategy::Skip,
                "overwrite" => self.conflict_strategy = ConflictStrategy::Overwrite,
                "prompt" => self.conflict_strategy = ConflictStrategy::Prompt,
                "backup" => self.conflict_strategy = ConflictStrategy::Backup,
                _ => {}
            }
        }
        
        if let Ok(watch) = env::var("SYNC_WATCH_ENABLED") {
            self.watch_enabled = watch.to_lowercase() == "true";
        }
        
        if let Ok(interval) = env::var("SYNC_INTERVAL") {
            if let Ok(parsed) = interval.parse() {
                self.sync_interval = Some(parsed);
            }
        }
        
        if let Ok(max_size) = env::var("SYNC_MAX_FILE_SIZE") {
            if let Ok(parsed) = max_size.parse() {
                self.max_file_size = Some(parsed);
            }
        }
    }
    
    pub fn validate(&self) -> Result<(), SyncError> {
        // Validate source directory exists
        if !self.source_dir.exists() {
            return Err(SyncError::ConfigError(
                format!("Source directory does not exist: {}", self.source_dir.display())
            ));
        }
        
        if !self.source_dir.is_dir() {
            return Err(SyncError::ConfigError(
                format!("Source path is not a directory: {}", self.source_dir.display())
            ));
        }
        
        // Validate target directory parent exists
        if let Some(parent) = self.target_dir.parent() {
            if !parent.exists() {
                return Err(SyncError::ConfigError(
                    format!("Target directory parent does not exist: {}", parent.display())
                ));
            }
        }
        
        // Validate patterns
        if self.patterns.is_empty() {
            return Err(SyncError::ConfigError(
                "At least one pattern must be specified".to_string()
            ));
        }
        
        // Validate sync interval
        if let Some(interval) = self.sync_interval {
            if interval == 0 {
                return Err(SyncError::ConfigError(
                    "Sync interval must be greater than 0".to_string()
                ));
            }
        }
        
        // Validate max file size
        if let Some(max_size) = self.max_file_size {
            if max_size == 0 {
                return Err(SyncError::ConfigError(
                    "Max file size must be greater than 0".to_string()
                ));
            }
        }
        
        Ok(())
    }
    
    pub fn to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), SyncError> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| SyncError::ConfigError(format!("Failed to serialize config: {}", e)))?;
        
        fs::write(path, content)
            .map_err(|e| SyncError::ConfigError(format!("Failed to write config file: {}", e)))?;
        
        Ok(())
    }
    
    pub fn get_env_variables(&self) -> HashMap<String, String> {
        let mut env_vars = HashMap::new();
        
        env_vars.insert("SYNC_SOURCE_DIR".to_string(), self.source_dir.display().to_string());
        env_vars.insert("SYNC_TARGET_DIR".to_string(), self.target_dir.display().to_string());
        env_vars.insert("SYNC_WATCH_ENABLED".to_string(), self.watch_enabled.to_string());
        
        let strategy_str = match self.conflict_strategy {
            ConflictStrategy::Skip => "skip",
            ConflictStrategy::Overwrite => "overwrite",
            ConflictStrategy::Prompt => "prompt",
            ConflictStrategy::Backup => "backup",
        };
        env_vars.insert("SYNC_CONFLICT_STRATEGY".to_string(), strategy_str.to_string());
        
        if let Some(interval) = self.sync_interval {
            env_vars.insert("SYNC_INTERVAL".to_string(), interval.to_string());
        }
        
        if let Some(max_size) = self.max_file_size {
            env_vars.insert("SYNC_MAX_FILE_SIZE".to_string(), max_size.to_string());
        }
        
        env_vars
    }
}