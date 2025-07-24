use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use crate::error::{SyncError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    pub source_dir: PathBuf,
    pub target_dirs: Vec<PathBuf>,
    pub watch_paths: Vec<PathBuf>,
    pub sync_patterns: SyncPatterns,
    pub conflict_resolution: ConflictResolution,
    pub sync_interval_seconds: u64,
    pub debounce_delay_ms: u64,
    pub max_file_size_mb: u64,
    pub compression_enabled: bool,
    pub backup_enabled: bool,
    pub backup_retention_days: u32,
    pub parallel_sync_limit: usize,
    pub retry_attempts: u32,
    pub retry_delay_ms: u64,
    pub progress_reporting: bool,
    pub log_level: String,
    pub custom_settings: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncPatterns {
    pub include_patterns: Vec<String>,
    pub exclude_patterns: Vec<String>,
    pub file_extensions: Vec<String>,
    pub ignore_hidden: bool,
    pub ignore_system: bool,
    pub min_file_size_bytes: u64,
    pub max_file_age_days: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    SourceWins,
    TargetWins,
    Newest,
    Largest,
    Interactive,
    Skip,
    Rename,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            source_dir: PathBuf::from("./source"),
            target_dirs: vec![PathBuf::from("./target")],
            watch_paths: vec![PathBuf::from("./source")],
            sync_patterns: SyncPatterns::default(),
            conflict_resolution: ConflictResolution::Newest,
            sync_interval_seconds: 60,
            debounce_delay_ms: 500,
            max_file_size_mb: 1000,
            compression_enabled: false,
            backup_enabled: true,
            backup_retention_days: 30,
            parallel_sync_limit: 4,
            retry_attempts: 3,
            retry_delay_ms: 1000,
            progress_reporting: true,
            log_level: "info".to_string(),
            custom_settings: HashMap::new(),
        }
    }
}

impl Default for SyncPatterns {
    fn default() -> Self {
        Self {
            include_patterns: vec!["*".to_string()],
            exclude_patterns: vec![
                "*.tmp".to_string(),
                "*.log".to_string(),
                ".DS_Store".to_string(),
                "Thumbs.db".to_string(),
            ],
            file_extensions: vec![],
            ignore_hidden: true,
            ignore_system: true,
            min_file_size_bytes: 0,
            max_file_age_days: None,
        }
    }
}

impl SyncConfig {
    pub fn from_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| SyncError::ConfigError(format!("Failed to read config file: {}", e)))?;
        
        let config: SyncConfig = toml::from_str(&content)
            .map_err(|e| SyncError::ConfigError(format!("Failed to parse config: {}", e)))?;
        
        config.validate()?;
        Ok(config)
    }

    pub fn to_file<P: AsRef<std::path::Path>>(&self, path: P) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| SyncError::ConfigError(format!("Failed to serialize config: {}", e)))?;
        
        std::fs::write(path, content)
            .map_err(|e| SyncError::ConfigError(format!("Failed to write config file: {}", e)))?;
        
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if !self.source_dir.exists() {
            return Err(SyncError::ConfigError(
                format!("Source directory does not exist: {}", self.source_dir.display())
            ));
        }

        if self.target_dirs.is_empty() {
            return Err(SyncError::ConfigError("At least one target directory must be specified".to_string()));
        }

        for target_dir in &self.target_dirs {
            if let Some(parent) = target_dir.parent() {
                if !parent.exists() {
                    return Err(SyncError::ConfigError(
                        format!("Target directory parent does not exist: {}", parent.display())
                    ));
                }
            }
        }

        if self.debounce_delay_ms > 10000 {
            return Err(SyncError::ConfigError("Debounce delay cannot exceed 10 seconds".to_string()));
        }

        if self.parallel_sync_limit == 0 || self.parallel_sync_limit > 32 {
            return Err(SyncError::ConfigError("Parallel sync limit must be between 1 and 32".to_string()));
        }

        Ok(())
    }

    pub fn get_custom_setting(&self, key: &str) -> Option<&String> {
        self.custom_settings.get(key)
    }

    pub fn set_custom_setting(&mut self, key: String, value: String) {
        self.custom_settings.insert(key, value);
    }
}