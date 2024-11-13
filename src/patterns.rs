//! Pattern-based file filtering module

use crate::{Result, SyncError};
use std::path::Path;

/// Pattern-based file filter for selective synchronization
#[derive(Debug, Clone)]
pub struct PatternFilter {
    include_patterns: Vec<String>,
    exclude_patterns: Vec<String>,
}

impl PatternFilter {
    /// Create a new pattern filter
    pub fn new() -> Self {
        Self {
            include_patterns: Vec::new(),
            exclude_patterns: Vec::new(),
        }
    }
    
    /// Add an include pattern (glob-style)
    pub fn include<S: Into<String>>(mut self, pattern: S) -> Self {
        self.include_patterns.push(pattern.into());
        self
    }
    
    /// Add an exclude pattern (glob-style)
    pub fn exclude<S: Into<String>>(mut self, pattern: S) -> Self {
        self.exclude_patterns.push(pattern.into());
        self
    }
    
    /// Check if a file path should be synchronized based on patterns
    pub fn should_sync<P: AsRef<Path>>(&self, path: P) -> Result<bool> {
        let path_str = path.as_ref().to_string_lossy();
        
        // If no include patterns specified, include everything by default
        let included = if self.include_patterns.is_empty() {
            true
        } else {
            self.include_patterns.iter()
                .any(|pattern| self.matches_pattern(&path_str, pattern))
        };
        
        // Check exclude patterns
        let excluded = self.exclude_patterns.iter()
            .any(|pattern| self.matches_pattern(&path_str, pattern));
        
        Ok(included && !excluded)
    }
    
    /// Simple glob-style pattern matching (basic implementation)
    fn matches_pattern(&self, path: &str, pattern: &str) -> bool {
        // Basic wildcard matching - can be enhanced with proper glob library later
        if pattern.contains('*') {
            let parts: Vec<&str> = pattern.split('*').collect();
            if parts.len() == 2 {
                let prefix = parts[0];
                let suffix = parts[1];
                return path.starts_with(prefix) && path.ends_with(suffix);
            }
        }
        
        path == pattern || path.ends_with(pattern)
    }
}

impl Default for PatternFilter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_basic_include_pattern() {
        let filter = PatternFilter::new().include("*.rs");
        
        assert!(filter.should_sync("main.rs").unwrap());
        assert!(filter.should_sync("lib.rs").unwrap());
        assert!(!filter.should_sync("README.md").unwrap());
    }
    
    #[test]
    fn test_exclude_pattern() {
        let filter = PatternFilter::new().exclude("*.tmp");
        
        assert!(filter.should_sync("main.rs").unwrap());
        assert!(!filter.should_sync("temp.tmp").unwrap());
    }
}
