use crate::error::{Result, SyncError};
use crate::patterns::PatternSet;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    pub source_dir: PathBuf,
    pub target_dir: PathBuf,
    pub patterns: PatternSet,
    pub conflict_strategy: ConflictStrategy,
    pub watch_enabled: bool,
    pub sync_interval: Option<u64>,
    pub max_file_size: Option<u64>,
    pub backup_enabled: bool,
    pub backup_dir: Option<PathBuf>,
    pub log_level: LogLevel,
    pub parallel_operations: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictStrategy {
    Skip,
    Overwrite,
    Backup,
    Interactive,
    Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            source_dir: PathBuf::from("."),
            target_dir: PathBuf::from("./target"),
            patterns: PatternSet::default(),
            conflict_strategy: ConflictStrategy::Skip,
            watch_enabled: true,
            sync_interval: Some(5000), // 5 seconds
            max_file_size: Some(100 * 1024 * 1024), // 100MB
            backup_enabled: false,
            backup_dir: None,
            log_level: LogLevel::Info,
            parallel_operations: 4,
        }
    }
}

impl SyncConfig {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path.as_ref())
            .map_err(|e| SyncError::ConfigError(format!("Failed to read config file: {}", e)))?;
        
        let mut config: SyncConfig = toml::from_str(&content)
            .map_err(|e| SyncError::ConfigError(format!("Invalid config format: {}", e)))?;
        
        config.apply_environment_overrides();
        config.validate()?;
        
        Ok(config)
    }
    
    pub fn from_env() -> Result<Self> {
        let mut config = Self::default();
        config.apply_environment_overrides();
        config.validate()?;
        Ok(config)
    }
    
    fn apply_environment_overrides(&mut self) {
        if let Ok(source) = env::var("SYNC_SOURCE_DIR") {
            self.source_dir = PathBuf::from(source);
        }
        
        if let Ok(target) = env::var("SYNC_TARGET_DIR") {
            self.target_dir = PathBuf::from(target);
        }
        
        if let Ok(strategy) = env::var("SYNC_CONFLICT_STRATEGY") {
            self.conflict_strategy = match strategy.to_lowercase().as_str() {
                "skip" => ConflictStrategy::Skip,
                "overwrite" => ConflictStrategy::Overwrite,
                "backup" => ConflictStrategy::Backup,
                "interactive" => ConflictStrategy::Interactive,
                "timestamp" => ConflictStrategy::Timestamp,
                _ => self.conflict_strategy.clone(),
            };
        }
        
        if let Ok(watch) = env::var("SYNC_WATCH_ENABLED") {
            self.watch_enabled = watch.parse().unwrap_or(self.watch_enabled);
        }
        
        if let Ok(interval) = env::var("SYNC_INTERVAL") {
            if let Ok(val) = interval.parse() {
                self.sync_interval = Some(val);
            }
        }
        
        if let Ok(max_size) = env::var("SYNC_MAX_FILE_SIZE") {
            if let Ok(val) = max_size.parse() {
                self.max_file_size = Some(val);
            }
        }
        
        if let Ok(backup) = env::var("SYNC_BACKUP_ENABLED") {
            self.backup_enabled = backup.parse().unwrap_or(self.backup_enabled);
        }
        
        if let Ok(backup_dir) = env::var("SYNC_BACKUP_DIR") {
            self.backup_dir = Some(PathBuf::from(backup_dir));
        }
        
        if let Ok(log_level) = env::var("SYNC_LOG_LEVEL") {
            self.log_level = match log_level.to_lowercase().as_str() {
                "error" => LogLevel::Error,
                "warn" => LogLevel::Warn,
                "info" => LogLevel::Info,
                "debug" => LogLevel::Debug,
                "trace" => LogLevel::Trace,
                _ => self.log_level.clone(),
            };
        }
        
        if let Ok(parallel) = env::var("SYNC_PARALLEL_OPERATIONS") {
            if let Ok(val) = parallel.parse() {
                self.parallel_operations = val;
            }
        }
    }
    
    pub fn validate(&self) -> Result<()> {
        // Validate source directory exists
        if !self.source_dir.exists() {
            return Err(SyncError::ConfigError(
                format!("Source directory does not exist: {:?}", self.source_dir)
            ));
        }
        
        if !self.source_dir.is_dir() {
            return Err(SyncError::ConfigError(
                format!("Source path is not a directory: {:?}", self.source_dir)
            ));
        }
        
        // Validate target directory parent exists
        if let Some(parent) = self.target_dir.parent() {
            if !parent.exists() {
                return Err(SyncError::ConfigError(
                    format!("Target directory parent does not exist: {:?}", parent)
                ));
            }
        }
        
        // Validate backup directory if backup is enabled
        if self.backup_enabled {
            if self.backup_dir.is_none() {
                return Err(SyncError::ConfigError(
                    "Backup directory must be specified when backup is enabled".to_string()
                ));
            }
            
            if let Some(backup_dir) = &self.backup_dir {
                if let Some(parent) = backup_dir.parent() {
                    if !parent.exists() {
                        return Err(SyncError::ConfigError(
                            format!("Backup directory parent does not exist: {:?}", parent)
                        ));
                    }
                }
            }
        }
        
        // Validate parallel operations count
        if self.parallel_operations == 0 {
            return Err(SyncError::ConfigError(
                "Parallel operations count must be greater than 0".to_string()
            ));
        }
        
        if self.parallel_operations > 32 {
            return Err(SyncError::ConfigError(
                "Parallel operations count should not exceed 32".to_string()
            ));
        }
        
        // Validate sync interval if specified
        if let Some(interval) = self.sync_interval {
            if interval < 1000 {
                return Err(SyncError::ConfigError(
                    "Sync interval must be at least 1000ms".to_string()
                ));
            }
        }
        
        Ok(())
    }
    
    pub fn to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| SyncError::ConfigError(format!("Failed to serialize config: {}", e)))?;
        
        fs::write(path.as_ref(), content)
            .map_err(|e| SyncError::ConfigError(format!("Failed to write config file: {}", e)))?;
        
        Ok(())
    }
    
    pub fn get_environment_info() -> HashMap<String, String> {
        let mut info = HashMap::new();
        
        let env_vars = [
            "SYNC_SOURCE_DIR",
            "SYNC_TARGET_DIR",
            "SYNC_CONFLICT_STRATEGY",
            "SYNC_WATCH_ENABLED",
            "SYNC_INTERVAL",
            "SYNC_MAX_FILE_SIZE",
            "SYNC_BACKUP_ENABLED",
            "SYNC_BACKUP_DIR",
            "SYNC_LOG_LEVEL",
            "SYNC_PARALLEL_OPERATIONS",
        ];
        
        for var in &env_vars {
            if let Ok(value) = env::var(var) {
                info.insert(var.to_string(), value);
            }
        }
        
        info
    }
}