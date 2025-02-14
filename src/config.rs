use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Configuration file not found: {0}")]
    FileNotFound(String),
    #[error("Failed to parse configuration: {0}")]
    ParseError(String),
    #[error("Invalid configuration: {0}")]
    ValidationError(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub patterns: Vec<String>,
    pub exclude_patterns: Vec<String>,
    pub conflict_resolution: ConflictResolution,
    pub watch_enabled: bool,
    pub sync_interval_seconds: Option<u64>,
    pub max_file_size_mb: Option<u64>,
    pub preserve_permissions: bool,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolution {
    SourceWins,
    DestinationWins,
    Newer,
    Prompt,
    Skip,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub sync: SyncConfig,
    pub logging: LoggingConfig,
    pub advanced: AdvancedConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file: Option<PathBuf>,
    pub console: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedConfig {
    pub worker_threads: Option<usize>,
    pub buffer_size: Option<usize>,
    pub retry_attempts: u32,
    pub retry_delay_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sync: SyncConfig {
                source: PathBuf::from("./source"),
                destination: PathBuf::from("./destination"),
                patterns: vec!["*".to_string()],
                exclude_patterns: vec![".git/**".to_string(), "*.tmp".to_string()],
                conflict_resolution: ConflictResolution::Newer,
                watch_enabled: true,
                sync_interval_seconds: Some(60),
                max_file_size_mb: Some(100),
                preserve_permissions: true,
                dry_run: false,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                file: None,
                console: true,
            },
            advanced: AdvancedConfig {
                worker_threads: None,
                buffer_size: Some(8192),
                retry_attempts: 3,
                retry_delay_ms: 1000,
            },
        }
    }
}

impl Config {
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(ConfigError::FileNotFound(path.to_string_lossy().to_string()));
        }

        let content = fs::read_to_string(path)?;
        let mut config: Config = toml::from_str(&content)
            .map_err(|e| ConfigError::ParseError(e.to_string()))?;

        // Apply environment variable overrides
        config.apply_env_overrides();
        config.validate()?;

        Ok(config)
    }

    pub fn load_from_env() -> Self {
        let mut config = Config::default();
        config.apply_env_overrides();
        config
    }

    fn apply_env_overrides(&mut self) {
        if let Ok(source) = env::var("FILESYNC_SOURCE") {
            self.sync.source = PathBuf::from(source);
        }
        if let Ok(dest) = env::var("FILESYNC_DESTINATION") {
            self.sync.destination = PathBuf::from(dest);
        }
        if let Ok(level) = env::var("FILESYNC_LOG_LEVEL") {
            self.logging.level = level;
        }
        if let Ok(dry_run) = env::var("FILESYNC_DRY_RUN") {
            self.sync.dry_run = dry_run.to_lowercase() == "true";
        }
        if let Ok(watch) = env::var("FILESYNC_WATCH_ENABLED") {
            self.sync.watch_enabled = watch.to_lowercase() == "true";
        }
        if let Ok(resolution) = env::var("FILESYNC_CONFLICT_RESOLUTION") {
            match resolution.to_lowercase().as_str() {
                "source_wins" => self.sync.conflict_resolution = ConflictResolution::SourceWins,
                "destination_wins" => self.sync.conflict_resolution = ConflictResolution::DestinationWins,
                "newer" => self.sync.conflict_resolution = ConflictResolution::Newer,
                "prompt" => self.sync.conflict_resolution = ConflictResolution::Prompt,
                "skip" => self.sync.conflict_resolution = ConflictResolution::Skip,
                _ => {}
            }
        }
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        // Validate paths exist or can be created
        if !self.sync.source.exists() {
            return Err(ConfigError::ValidationError(
                format!("Source path does not exist: {}", self.sync.source.display())
            ));
        }

        // Validate logging level
        match self.logging.level.to_lowercase().as_str() {
            "trace" | "debug" | "info" | "warn" | "error" => {},
            _ => return Err(ConfigError::ValidationError(
                format!("Invalid log level: {}", self.logging.level)
            )),
        }

        // Validate numeric values
        if self.advanced.retry_attempts == 0 {
            return Err(ConfigError::ValidationError(
                "Retry attempts must be greater than 0".to_string()
            ));
        }

        if self.advanced.retry_delay_ms == 0 {
            return Err(ConfigError::ValidationError(
                "Retry delay must be greater than 0".to_string()
            ));
        }

        Ok(())
    }

    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), ConfigError> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| ConfigError::ParseError(e.to_string()))?;
        fs::write(path, content)?;
        Ok(())
    }
}