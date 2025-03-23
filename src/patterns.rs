use crate::error::{SyncError, Result};
use glob::{Pattern, PatternError};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct PatternMatcher {
    include_patterns: Vec<Pattern>,
    exclude_patterns: Vec<Pattern>,
}

impl PatternMatcher {
    pub fn new(include: Vec<String>, exclude: Vec<String>) -> Result<Self> {
        let include_patterns = include
            .into_iter()
            .map(|p| Pattern::new(&p))
            .collect::<std::result::Result<Vec<_>, PatternError>>()
            .map_err(|e| SyncError::Pattern(format!("Invalid include pattern: {}", e)))?;

        let exclude_patterns = exclude
            .into_iter()
            .map(|p| Pattern::new(&p))
            .collect::<std::result::Result<Vec<_>, PatternError>>()
            .map_err(|e| SyncError::Pattern(format!("Invalid exclude pattern: {}", e)))?;

        Ok(Self {
            include_patterns,
            exclude_patterns,
        })
    }

    pub fn should_sync(&self, path: &Path) -> Result<bool> {
        let path_str = path.to_str()
            .ok_or_else(|| SyncError::Pattern(
                format!("Path contains invalid UTF-8: {}", path.display())
            ))?;

        // First check if explicitly excluded
        for pattern in &self.exclude_patterns {
            if pattern.matches(path_str) {
                return Ok(false);
            }
        }

        // Then check if included
        for pattern in &self.include_patterns {
            if pattern.matches(path_str) {
                return Ok(true);
            }
        }

        Ok(false)
    }

    pub fn matches_any_include(&self, path: &Path) -> Result<bool> {
        let path_str = path.to_str()
            .ok_or_else(|| SyncError::Pattern(
                format!("Path contains invalid UTF-8: {}", path.display())
            ))?;

        Ok(self.include_patterns.iter().any(|p| p.matches(path_str)))
    }

    pub fn matches_any_exclude(&self, path: &Path) -> Result<bool> {
        let path_str = path.to_str()
            .ok_or_else(|| SyncError::Pattern(
                format!("Path contains invalid UTF-8: {}", path.display())
            ))?;

        Ok(self.exclude_patterns.iter().any(|p| p.matches(path_str)))
    }

    pub fn filter_paths<P: AsRef<Path>>(&self, paths: Vec<P>) -> Result<Vec<P>> {
        let mut filtered = Vec::new();
        
        for path in paths {
            if self.should_sync(path.as_ref())? {
                filtered.push(path);
            }
        }
        
        Ok(filtered)
    }
}