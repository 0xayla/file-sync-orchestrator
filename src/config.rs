use std::collections::HashMap;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::error::{SyncError, SyncResult};

/// Configuration for file synchronization operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    /// Source directory to sync from
    pub source_dir: PathBuf,
    /// Target directory to sync to
    pub target_dir: PathBuf,
    /// Include patterns for file filtering
    pub include_patterns: Vec<String>,
    /// Exclude patterns for file filtering
    pub exclude_patterns: Vec<String>,
    /// Conflict resolution strategy
    pub conflict_resolution: ConflictStrategy,
    /// Whether to enable recursive synchronization
    pub recursive: bool,
    /// Whether to follow symbolic links
    pub follow_symlinks: bool,
    /// Maximum file size to sync (in bytes, None for unlimited)
    pub max_file_size: Option<u64>,
    /// File operation timeout in seconds
    pub timeout_seconds: u64,
    /// Whether to preserve file timestamps
    pub preserve_timestamps: bool,
    /// Whether to preserve file permissions
    pub preserve_permissions: bool,
    /// Custom sync options
    pub custom_options: HashMap<String, String>,
}

/// Conflict resolution strategies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictStrategy {
    /// Overwrite target with source
    OverwriteTarget,
    /// Skip conflicted files
    Skip,
    /// Keep both files with suffix
    KeepBoth,
    /// Use newest file based on modification time
    UseNewest,
    /// Use largest file based on size
    UseLargest,
    /// Prompt user for resolution (interactive mode)
    Prompt,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            source_dir: PathBuf::from("./source"),
            target_dir: PathBuf::from("./target"),
            include_patterns: vec!["*".to_string()],
            exclude_patterns: vec![],
            conflict_resolution: ConflictStrategy::Skip,
            recursive: true,
            follow_symlinks: false,
            max_file_size: None,
            timeout_seconds: 30,
            preserve_timestamps: true,
            preserve_permissions: true,
            custom_options: HashMap::new(),
        }
    }
}

impl SyncConfig {
    /// Create a new configuration with source and target directories
    pub fn new<P: Into<PathBuf>>(source: P, target: P) -> Self {
        Self {
            source_dir: source.into(),
            target_dir: target.into(),
            ..Default::default()
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> SyncResult<()> {
        // Check if source directory exists
        if !self.source_dir.exists() {
            return Err(SyncError::config(format!(
                "Source directory does not exist: {}",
                self.source_dir.display()
            )));
        }

        // Check if source is a directory
        if !self.source_dir.is_dir() {
            return Err(SyncError::config(format!(
                "Source path is not a directory: {}",
                self.source_dir.display()
            )));
        }

        // Validate patterns
        if self.include_patterns.is_empty() {
            return Err(SyncError::config(
                "At least one include pattern must be specified".to_string()
            ));
        }

        // Validate timeout
        if self.timeout_seconds == 0 {
            return Err(SyncError::config(
                "Timeout must be greater than 0".to_string()
            ));
        }

        // Validate max file size
        if let Some(max_size) = self.max_file_size {
            if max_size == 0 {
                return Err(SyncError::config(
                    "Max file size must be greater than 0 if specified".to_string()
                ));
            }
        }

        Ok(())
    }

    /// Set include patterns
    pub fn with_include_patterns(mut self, patterns: Vec<String>) -> Self {
        self.include_patterns = patterns;
        self
    }

    /// Set exclude patterns
    pub fn with_exclude_patterns(mut self, patterns: Vec<String>) -> Self {
        self.exclude_patterns = patterns;
        self
    }

    /// Set conflict resolution strategy
    pub fn with_conflict_strategy(mut self, strategy: ConflictStrategy) -> Self {
        self.conflict_resolution = strategy;
        self
    }

    /// Enable or disable recursive synchronization
    pub fn with_recursive(mut self, recursive: bool) -> Self {
        self.recursive = recursive;
        self
    }

    /// Set maximum file size limit
    pub fn with_max_file_size(mut self, max_size: Option<u64>) -> Self {
        self.max_file_size = max_size;
        self
    }

    /// Set operation timeout
    pub fn with_timeout(mut self, timeout_seconds: u64) -> Self {
        self.timeout_seconds = timeout_seconds;
        self
    }

    /// Load configuration from file
    pub fn load_from_file<P: AsRef<std::path::Path>>(path: P) -> SyncResult<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| SyncError::config(format!("Failed to read config file: {}", e)))?;
        
        let config: SyncConfig = toml::from_str(&content)
            .map_err(|e| SyncError::config(format!("Failed to parse config file: {}", e)))?;
        
        config.validate()?;
        Ok(config)
    }

    /// Save configuration to file
    pub fn save_to_file<P: AsRef<std::path::Path>>(&self, path: P) -> SyncResult<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| SyncError::config(format!("Failed to serialize config: {}", e)))?;
        
        std::fs::write(path, content)
            .map_err(|e| SyncError::config(format!("Failed to write config file: {}", e)))?;
        
        Ok(())
    }
}