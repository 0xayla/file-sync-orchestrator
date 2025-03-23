use crate::error::{SyncError, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub source_dir: PathBuf,
    pub target_dir: PathBuf,
    pub sync_patterns: Vec<String>,
    pub ignore_patterns: Vec<String>,
    pub conflict_resolution: ConflictResolution,
    pub watch_enabled: bool,
    pub backup_enabled: bool,
    pub max_file_size: Option<u64>,
    pub sync_hidden_files: bool,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    Skip,
    Overwrite,
    Rename,
    Prompt,
    Newer,
    Larger,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            source_dir: PathBuf::from("./source"),
            target_dir: PathBuf::from("./target"),
            sync_patterns: vec!["**/*".to_string()],
            ignore_patterns: vec![
                "**/.git/**".to_string(),
                "**/.DS_Store".to_string(),
                "**/Thumbs.db".to_string(),
            ],
            conflict_resolution: ConflictResolution::Prompt,
            watch_enabled: true,
            backup_enabled: false,
            max_file_size: Some(100 * 1024 * 1024), // 100MB
            sync_hidden_files: false,
            dry_run: false,
        }
    }
}

impl Config {
    pub fn from_file(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| SyncError::Config(format!("Failed to read config file '{}': {}", path.display(), e)))?;
        
        let config: Config = toml::from_str(&content)
            .map_err(|e| SyncError::Config(format!("Failed to parse config file: {}", e)))?;
        
        config.validate()?;
        Ok(config)
    }

    pub fn save_to_file(&self, path: &PathBuf) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| SyncError::Config(format!("Failed to serialize config: {}", e)))?;
        
        std::fs::write(path, content)
            .map_err(|e| SyncError::Config(format!("Failed to write config file '{}': {}", path.display(), e)))?;
        
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if !self.source_dir.exists() {
            return Err(SyncError::Validation(
                format!("Source directory '{}' does not exist", self.source_dir.display())
            ));
        }

        if !self.source_dir.is_dir() {
            return Err(SyncError::Validation(
                format!("Source path '{}' is not a directory", self.source_dir.display())
            ));
        }

        if self.sync_patterns.is_empty() {
            return Err(SyncError::Validation(
                "At least one sync pattern must be specified".to_string()
            ));
        }

        if let Some(max_size) = self.max_file_size {
            if max_size == 0 {
                return Err(SyncError::Validation(
                    "Max file size must be greater than 0".to_string()
                ));
            }
        }

        Ok(())
    }

    pub fn merge_with_args(&mut self, args: ConfigArgs) {
        if let Some(source) = args.source_dir {
            self.source_dir = source;
        }
        if let Some(target) = args.target_dir {
            self.target_dir = target;
        }
        if args.dry_run {
            self.dry_run = true;
        }
        if let Some(watch) = args.watch_enabled {
            self.watch_enabled = watch;
        }
    }
}

#[derive(Debug, Default)]
pub struct ConfigArgs {
    pub source_dir: Option<PathBuf>,
    pub target_dir: Option<PathBuf>,
    pub dry_run: bool,
    pub watch_enabled: Option<bool>,
}