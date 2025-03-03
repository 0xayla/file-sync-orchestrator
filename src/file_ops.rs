use std::fs;
use std::path::{Path, PathBuf};
use crate::error::{SyncError, SyncResult, ErrorContext};
use crate::metadata::FileMetadata;

/// Core file operations for synchronization
pub struct FileOperations;

impl FileOperations {
    /// Copy a file from source to destination with metadata preservation
    pub fn copy_file(source: &Path, dest: &Path) -> SyncResult<()> {
        // Ensure destination directory exists
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .with_path_context(parent.to_path_buf(), "create_dir_all")?;
        }

        // Copy the file
        fs::copy(source, dest)
            .with_sync_context(source.to_path_buf(), dest.to_path_buf(), "copy")?;

        // Preserve timestamps if possible
        if let Ok(metadata) = fs::metadata(source) {
            let _ = fs::set_permissions(dest, metadata.permissions());
        }

        Ok(())
    }

    /// Move a file from source to destination
    pub fn move_file(source: &Path, dest: &Path) -> SyncResult<()> {
        // Ensure destination directory exists
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .with_path_context(parent.to_path_buf(), "create_dir_all")?;
        }

        // Try rename first (fastest for same filesystem)
        match fs::rename(source, dest) {
            Ok(()) => Ok(()),
            Err(_) => {
                // Fall back to copy + remove
                Self::copy_file(source, dest)?;
                fs::remove_file(source)
                    .with_path_context(source.to_path_buf(), "remove_file")?;
                Ok(())
            }
        }
    }

    /// Remove a file safely
    pub fn remove_file(path: &Path) -> SyncResult<()> {
        if path.exists() {
            fs::remove_file(path)
                .with_path_context(path.to_path_buf(), "remove_file")?;
        }
        Ok(())
    }

    /// Create a directory recursively
    pub fn create_dir_all(path: &Path) -> SyncResult<()> {
        fs::create_dir_all(path)
            .with_path_context(path.to_path_buf(), "create_dir_all")?;
        Ok(())
    }

    /// Remove a directory and all its contents
    pub fn remove_dir_all(path: &Path) -> SyncResult<()> {
        if path.exists() {
            fs::remove_dir_all(path)
                .with_path_context(path.to_path_buf(), "remove_dir_all")?;
        }
        Ok(())
    }

    /// Get file metadata with error context
    pub fn get_metadata(path: &Path) -> SyncResult<FileMetadata> {
        let metadata = fs::metadata(path)
            .with_path_context(path.to_path_buf(), "metadata")?;
        
        FileMetadata::from_std_metadata(&metadata, path)
            .map_err(|e| SyncError::Io {
                source: e,
                path: Some(path.to_path_buf()),
                operation: "parse_metadata".to_string(),
            })
    }

    /// Check if two files are identical by comparing metadata and content
    pub fn files_identical(path1: &Path, path2: &Path) -> SyncResult<bool> {
        let meta1 = Self::get_metadata(path1)?;
        let meta2 = Self::get_metadata(path2)?;

        // Quick check: different sizes mean different files
        if meta1.size != meta2.size {
            return Ok(false);
        }

        // For small files, compare content directly
        if meta1.size < 1024 * 1024 { // 1MB threshold
            let content1 = fs::read(path1)
                .with_path_context(path1.to_path_buf(), "read")?;
            let content2 = fs::read(path2)
                .with_path_context(path2.to_path_buf(), "read")?;
            return Ok(content1 == content2);
        }

        // For larger files, compare modification times as heuristic
        Ok(meta1.modified == meta2.modified)
    }

    /// List directory contents with error handling
    pub fn list_dir_contents(path: &Path) -> SyncResult<Vec<PathBuf>> {
        let mut entries = Vec::new();
        
        let dir_entries = fs::read_dir(path)
            .with_path_context(path.to_path_buf(), "read_dir")?;

        for entry in dir_entries {
            let entry = entry
                .with_path_context(path.to_path_buf(), "read_dir_entry")?;
            entries.push(entry.path());
        }

        Ok(entries)
    }

    /// Ensure a path exists and is accessible
    pub fn ensure_path_accessible(path: &Path) -> SyncResult<()> {
        if !path.exists() {
            return Err(SyncError::Io {
                source: std::io::Error::new(std::io::ErrorKind::NotFound, "Path does not exist"),
                path: Some(path.to_path_buf()),
                operation: "access_check".to_string(),
            });
        }

        // Try to read metadata to check accessibility
        fs::metadata(path)
            .with_path_context(path.to_path_buf(), "access_check")?;

        Ok(())
    }
}