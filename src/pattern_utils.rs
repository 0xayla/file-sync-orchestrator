use std::path::Path;
use crate::patterns::{PatternSet, PatternMatcher};
use crate::error::SyncError;

/// Utility functions for working with patterns
pub struct PatternUtils;

impl PatternUtils {
    /// Parse patterns from a gitignore-style string
    pub fn parse_gitignore_patterns(content: &str) -> Result<PatternSet, SyncError> {
        let mut pattern_set = PatternSet::new();
        
        for line in content.lines() {
            let line = line.trim();
            
            // Skip empty lines and comments
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            
            let (pattern, is_exclude) = if line.starts_with('!') {
                (&line[1..], false) // Negation pattern - include
            } else {
                (line, true) // Normal pattern - exclude
            };
            
            pattern_set.add_pattern(pattern.to_string(), is_exclude)?;
        }
        
        Ok(pattern_set)
    }
    
    /// Create common file extension patterns
    pub fn create_extension_filter(extensions: &[&str], exclude: bool) -> Result<PatternSet, SyncError> {
        let mut pattern_set = PatternSet::new();
        
        for ext in extensions {
            let pattern = if ext.starts_with('.') {
                format!("**/*{}", ext)
            } else {
                format!("**/*.{}", ext)
            };
            
            pattern_set.add_pattern(pattern, exclude)?;
        }
        
        Ok(pattern_set)
    }
    
    /// Create size-based filtering patterns (conceptual - would need file metadata)
    pub fn should_sync_by_size(path: &Path, max_size_mb: u64) -> Result<bool, SyncError> {
        match std::fs::metadata(path) {
            Ok(metadata) => {
                let size_mb = metadata.len() / (1024 * 1024);
                Ok(size_mb <= max_size_mb)
            }
            Err(e) => Err(SyncError::IoError(e))
        }
    }
    
    /// Optimize pattern set by removing redundant patterns
    pub fn optimize_patterns(patterns: &mut PatternSet) {
        // Clear cache to force re-evaluation
        patterns.clear_cache();
        
        // Note: More sophisticated optimization could be implemented here
        // such as detecting overlapping patterns, redundant exclusions, etc.
    }
    
    /// Validate pattern syntax before adding to set
    pub fn validate_pattern(pattern: &str) -> Result<(), SyncError> {
        // Check for obviously invalid patterns
        if pattern.is_empty() {
            return Err(SyncError::InvalidPattern("Empty pattern".to_string()));
        }
        
        if pattern.contains("//") {
            return Err(SyncError::InvalidPattern("Double slash not allowed".to_string()));
        }
        
        // Try to create a test pattern to validate regex compilation
        crate::patterns::GlobPattern::new(pattern.to_string(), false)?;
        
        Ok(())
    }
}

/// Builder for creating complex pattern sets
pub struct PatternBuilder {
    pattern_set: PatternSet,
}

impl PatternBuilder {
    pub fn new() -> Self {
        PatternBuilder {
            pattern_set: PatternSet::new(),
        }
    }
    
    pub fn include(mut self, pattern: &str) -> Result<Self, SyncError> {
        PatternUtils::validate_pattern(pattern)?;
        self.pattern_set.add_pattern(pattern.to_string(), false)?;
        Ok(self)
    }
    
    pub fn exclude(mut self, pattern: &str) -> Result<Self, SyncError> {
        PatternUtils::validate_pattern(pattern)?;
        self.pattern_set.add_pattern(pattern.to_string(), true)?;
        Ok(self)
    }
    
    pub fn include_extensions(mut self, extensions: &[&str]) -> Result<Self, SyncError> {
        let ext_patterns = PatternUtils::create_extension_filter(extensions, false)?;
        for pattern in &ext_patterns.patterns {
            self.pattern_set.add_pattern(pattern.pattern.clone(), pattern.is_exclude)?;
        }
        Ok(self)
    }
    
    pub fn exclude_extensions(mut self, extensions: &[&str]) -> Result<Self, SyncError> {
        let ext_patterns = PatternUtils::create_extension_filter(extensions, true)?;
        for pattern in &ext_patterns.patterns {
            self.pattern_set.add_pattern(pattern.pattern.clone(), pattern.is_exclude)?;
        }
        Ok(self)
    }
    
    pub fn build(mut self) -> PatternSet {
        PatternUtils::optimize_patterns(&mut self.pattern_set);
        self.pattern_set
    }
}

impl Default for PatternBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    
    #[test]
    fn test_gitignore_parsing() {
        let gitignore_content = r#"
# Comments are ignored
*.tmp
*.log
!important.log
        "#;
        
        let pattern_set = PatternUtils::parse_gitignore_patterns(gitignore_content).unwrap();
        assert_eq!(pattern_set.pattern_count(), 3);
    }
    
    #[test]
    fn test_pattern_builder() {
        let pattern_set = PatternBuilder::new()
            .include("*.rs")
            .unwrap()
            .exclude("target/**")
            .unwrap()
            .exclude_extensions(&[".tmp", ".log"])
            .unwrap()
            .build();
            
        assert!(pattern_set.pattern_count() > 0);
    }
}