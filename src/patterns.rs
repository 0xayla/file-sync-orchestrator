use std::collections::HashSet;
use std::path::Path;
use serde::{Deserialize, Serialize};
use crate::error::SyncError;
use crate::pattern_utils::{PatternMatcher, normalize_path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternConfig {
    pub include_patterns: Vec<String>,
    pub exclude_patterns: Vec<String>,
    pub case_sensitive: bool,
    pub follow_symlinks: bool,
    pub max_depth: Option<usize>,
}

impl Default for PatternConfig {
    fn default() -> Self {
        Self {
            include_patterns: vec!["*".to_string()],
            exclude_patterns: Vec::new(),
            case_sensitive: true,
            follow_symlinks: false,
            max_depth: None,
        }
    }
}

pub struct PatternFilter {
    matcher: PatternMatcher,
    config: PatternConfig,
    ignored_paths: HashSet<String>,
}

impl PatternFilter {
    pub fn new(config: PatternConfig) -> Result<Self, SyncError> {
        let mut matcher = PatternMatcher::new();
        
        // Add include patterns with normal priority
        for pattern in &config.include_patterns {
            let processed = if config.case_sensitive {
                pattern.clone()
            } else {
                pattern.to_lowercase()
            };
            matcher.add_pattern(&processed, 0)?;
        }
        
        // Add exclude patterns with higher priority
        for pattern in &config.exclude_patterns {
            let processed = if config.case_sensitive {
                format!("!{}", pattern)
            } else {
                format!("!{}", pattern.to_lowercase())
            };
            matcher.add_pattern(&processed, 10)?;
        }
        
        Ok(Self {
            matcher,
            config,
            ignored_paths: HashSet::new(),
        })
    }
    
    pub fn should_include(&self, path: &Path) -> bool {
        let normalized = normalize_path(path);
        let path_str = normalized.to_string_lossy();
        
        // Check if path is in ignored set
        if self.ignored_paths.contains(&path_str.to_string()) {
            return false;
        }
        
        // Check depth limit
        if let Some(max_depth) = self.config.max_depth {
            if normalized.components().count() > max_depth {
                return false;
            }
        }
        
        // Check symlinks
        if !self.config.follow_symlinks && path.is_symlink() {
            return false;
        }
        
        // Apply pattern matching
        let test_path = if self.config.case_sensitive {
            normalized.as_path()
        } else {
            Path::new(&path_str.to_lowercase())
        };
        
        self.matcher.matches(test_path)
    }
    
    pub fn add_ignore_path<P: AsRef<Path>>(&mut self, path: P) {
        let normalized = normalize_path(path.as_ref());
        self.ignored_paths.insert(normalized.to_string_lossy().to_string());
    }
    
    pub fn remove_ignore_path<P: AsRef<Path>>(&mut self, path: P) {
        let normalized = normalize_path(path.as_ref());
        self.ignored_paths.remove(&normalized.to_string_lossy().to_string());
    }
    
    pub fn clear_ignored_paths(&mut self) {
        self.ignored_paths.clear();
    }
    
    pub fn get_matching_patterns(&self, path: &Path) -> Vec<String> {
        let normalized = normalize_path(path);
        let test_path = if self.config.case_sensitive {
            normalized.as_path()
        } else {
            Path::new(&normalized.to_string_lossy().to_lowercase())
        };
        
        self.matcher.get_matching_patterns(test_path)
            .iter()
            .map(|p| p.raw.clone())
            .collect()
    }
    
    pub fn update_config(&mut self, config: PatternConfig) -> Result<(), SyncError> {
        *self = Self::new(config)?;
        Ok(())
    }
    
    pub fn config(&self) -> &PatternConfig {
        &self.config
    }
    
    pub fn pattern_count(&self) -> usize {
        self.matcher.pattern_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    
    #[test]
    fn test_include_pattern() {
        let config = PatternConfig {
            include_patterns: vec!["*.rs".to_string()],
            exclude_patterns: vec![],
            ..Default::default()
        };
        
        let filter = PatternFilter::new(config).unwrap();
        
        assert!(filter.should_include(Path::new("main.rs")));
        assert!(!filter.should_include(Path::new("readme.txt")));
    }
    
    #[test]
    fn test_exclude_pattern() {
        let config = PatternConfig {
            include_patterns: vec!["*".to_string()],
            exclude_patterns: vec!["*.tmp".to_string()],
            ..Default::default()
        };
        
        let filter = PatternFilter::new(config).unwrap();
        
        assert!(filter.should_include(Path::new("file.txt")));
        assert!(!filter.should_include(Path::new("temp.tmp")));
    }
    
    #[test]
    fn test_depth_limit() {
        let config = PatternConfig {
            include_patterns: vec!["*".to_string()],
            exclude_patterns: vec![],
            max_depth: Some(2),
            ..Default::default()
        };
        
        let filter = PatternFilter::new(config).unwrap();
        
        assert!(filter.should_include(Path::new("dir/file.txt")));
        assert!(!filter.should_include(Path::new("dir/subdir/deep/file.txt")));
    }
}