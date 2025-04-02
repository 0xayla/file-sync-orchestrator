//! Directory and path validation utilities
//!
//! This module provides functionality to validate and sanitize file paths
//! and directory structures for safe synchronization operations.

use std::path::{Path, PathBuf};
use std::fs;
use crate::error::SyncError;

/// Validates and sanitizes a directory path for synchronization
pub struct PathValidator {
    /// Maximum allowed path length
    max_path_length: usize,
    /// Whether to allow hidden directories
    allow_hidden: bool,
    /// List of forbidden path components
    forbidden_components: Vec<String>,
}

impl Default for PathValidator {
    fn default() -> Self {
        Self {
            max_path_length: 4096,
            allow_hidden: false,
            forbidden_components: vec![
                "../..".to_string(),
                ".git".to_string(),
                "node_modules".to_string(),
                "target".to_string(),
                ".DS_Store".to_string(),
            ],
        }
    }
}

impl PathValidator {
    /// Creates a new path validator with custom settings
    pub fn new(max_path_length: usize, allow_hidden: bool) -> Self {
        Self {
            max_path_length,
            allow_hidden,
            ..Default::default()
        }
    }

    /// Adds a forbidden path component
    pub fn add_forbidden_component(&mut self, component: &str) {
        self.forbidden_components.push(component.to_string());
    }

    /// Validates a path for synchronization safety
    pub fn validate_path(&self, path: &Path) -> Result<(), SyncError> {
        // Check path length
        if path.to_string_lossy().len() > self.max_path_length {
            return Err(SyncError::InvalidPath(format!(
                "Path too long: {} characters (max: {})",
                path.to_string_lossy().len(),
                self.max_path_length
            )));
        }

        // Check for forbidden components
        for component in path.components() {
            let component_str = component.as_os_str().to_string_lossy();
            
            // Check against forbidden list
            if self.forbidden_components.iter().any(|forbidden| {
                component_str.contains(forbidden)
            }) {
                return Err(SyncError::InvalidPath(format!(
                    "Forbidden path component: {}", component_str
                )));
            }

            // Check hidden directories if not allowed
            if !self.allow_hidden && component_str.starts_with('.') && component_str != "." {
                return Err(SyncError::InvalidPath(format!(
                    "Hidden path component not allowed: {}", component_str
                )));
            }
        }

        // Check for path traversal attempts
        if path.to_string_lossy().contains("..") {
            return Err(SyncError::InvalidPath(
                "Path traversal detected".to_string()
            ));
        }

        Ok(())
    }

    /// Sanitizes a path by removing or replacing invalid components
    pub fn sanitize_path(&self, path: &Path) -> Result<PathBuf, SyncError> {
        let mut sanitized = PathBuf::new();
        
        for component in path.components() {
            let component_str = component.as_os_str().to_string_lossy();
            
            // Skip forbidden components
            if self.forbidden_components.iter().any(|forbidden| {
                component_str.contains(forbidden)
            }) {
                continue;
            }

            // Skip hidden components if not allowed
            if !self.allow_hidden && component_str.starts_with('.') && component_str != "." {
                continue;
            }

            // Skip path traversal attempts
            if component_str == ".." {
                continue;
            }

            sanitized.push(component);
        }

        // Validate the sanitized path
        self.validate_path(&sanitized)?;
        
        Ok(sanitized)
    }
}

/// Validates that a directory is suitable for synchronization
pub fn validate_sync_directory(path: &Path) -> Result<(), SyncError> {
    // Check if path exists
    if !path.exists() {
        return Err(SyncError::InvalidPath(format!(
            "Directory does not exist: {}", path.display()
        )));
    }

    // Check if it's actually a directory
    if !path.is_dir() {
        return Err(SyncError::InvalidPath(format!(
            "Path is not a directory: {}", path.display()
        )));
    }

    // Check read permissions
    match fs::read_dir(path) {
        Ok(_) => {},
        Err(e) => {
            return Err(SyncError::InvalidPath(format!(
                "Cannot read directory {}: {}", path.display(), e
            )));
        }
    }

    // Check if directory is writable by attempting to create a temporary file
    let temp_file = path.join(".sync_test_file");
    match fs::write(&temp_file, b"test") {
        Ok(_) => {
            // Clean up the test file
            let _ = fs::remove_file(&temp_file);
        },
        Err(e) => {
            return Err(SyncError::InvalidPath(format!(
                "Directory is not writable {}: {}", path.display(), e
            )));
        }
    }

    Ok(())
}

/// Checks if two paths would create a circular synchronization
pub fn check_circular_sync(source: &Path, destination: &Path) -> Result<(), SyncError> {
    // Canonicalize paths to resolve symlinks and relative components
    let canonical_source = source.canonicalize().map_err(|e| {
        SyncError::InvalidPath(format!(
            "Cannot canonicalize source path {}: {}", source.display(), e
        ))
    })?;
    
    let canonical_dest = destination.canonicalize().map_err(|e| {
        SyncError::InvalidPath(format!(
            "Cannot canonicalize destination path {}: {}", destination.display(), e
        ))
    })?;

    // Check if destination is a subdirectory of source
    if canonical_dest.starts_with(&canonical_source) {
        return Err(SyncError::InvalidPath(
            "Destination is a subdirectory of source - would create infinite loop".to_string()
        ));
    }

    // Check if source is a subdirectory of destination
    if canonical_source.starts_with(&canonical_dest) {
        return Err(SyncError::InvalidPath(
            "Source is a subdirectory of destination - would create infinite loop".to_string()
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_path_validation() {
        let validator = PathValidator::default();
        
        // Valid path
        let valid_path = Path::new("src/main.rs");
        assert!(validator.validate_path(valid_path).is_ok());
        
        // Path with forbidden component
        let forbidden_path = Path::new("src/.git/config");
        assert!(validator.validate_path(forbidden_path).is_err());
        
        // Path traversal
        let traversal_path = Path::new("../../../etc/passwd");
        assert!(validator.validate_path(traversal_path).is_err());
    }

    #[test]
    fn test_path_sanitization() {
        let validator = PathValidator::default();
        
        let dirty_path = Path::new("src/../.git/config");
        let sanitized = validator.sanitize_path(dirty_path).unwrap();
        assert_eq!(sanitized, Path::new("src/config"));
    }

    #[test]
    fn test_directory_validation() {
        let temp_dir = TempDir::new().unwrap();
        
        // Valid directory
        assert!(validate_sync_directory(temp_dir.path()).is_ok());
        
        // Non-existent directory
        let non_existent = temp_dir.path().join("does_not_exist");
        assert!(validate_sync_directory(&non_existent).is_err());
        
        // File instead of directory
        let file_path = temp_dir.path().join("test_file");
        fs::write(&file_path, b"test").unwrap();
        assert!(validate_sync_directory(&file_path).is_err());
    }

    #[test]
    fn test_circular_sync_detection() {
        let temp_dir = TempDir::new().unwrap();
        let subdir = temp_dir.path().join("subdir");
        fs::create_dir(&subdir).unwrap();
        
        // Should detect circular sync
        assert!(check_circular_sync(temp_dir.path(), &subdir).is_err());
        assert!(check_circular_sync(&subdir, temp_dir.path()).is_err());
        
        // Should allow parallel directories
        let other_dir = TempDir::new().unwrap();
        assert!(check_circular_sync(temp_dir.path(), other_dir.path()).is_ok());
    }
}