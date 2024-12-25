use std::fs;
use std::path::Path;
use std::io::Result as IoResult;
use crate::error::SyncError;

/// File operation types for tracking changes
#[derive(Debug, Clone, PartialEq)]
pub enum FileOperation {
    Create,
    Modify,
    Delete,
    Move { from: String, to: String },
}

/// Safely copy a file from source to destination
pub fn copy_file(src: &Path, dest: &Path) -> Result<(), SyncError> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| SyncError::IoError(format!("Failed to create directory: {}", e)))?;
    }
    
    fs::copy(src, dest)
        .map_err(|e| SyncError::IoError(format!("Failed to copy file: {}", e)))?;
    
    Ok(())
}

/// Move a file from source to destination
pub fn move_file(src: &Path, dest: &Path) -> Result<(), SyncError> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| SyncError::IoError(format!("Failed to create directory: {}", e)))?;
    }
    
    fs::rename(src, dest)
        .map_err(|e| SyncError::IoError(format!("Failed to move file: {}", e)))?;
    
    Ok(())
}

/// Delete a file or directory
pub fn delete_path(path: &Path) -> Result<(), SyncError> {
    if path.is_dir() {
        fs::remove_dir_all(path)
            .map_err(|e| SyncError::IoError(format!("Failed to delete directory: {}", e)))?;
    } else {
        fs::remove_file(path)
            .map_err(|e| SyncError::IoError(format!("Failed to delete file: {}", e)))?;
    }
    
    Ok(())
}

/// Get file metadata and size
pub fn get_file_info(path: &Path) -> IoResult<(u64, std::time::SystemTime)> {
    let metadata = fs::metadata(path)?;
    let size = metadata.len();
    let modified = metadata.modified()?;
    Ok((size, modified))
}

/// Create directory structure if it doesn't exist
pub fn ensure_directory(path: &Path) -> Result<(), SyncError> {
    if !path.exists() {
        fs::create_dir_all(path)
            .map_err(|e| SyncError::IoError(format!("Failed to create directory: {}", e)))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_copy_file() {
        let temp_dir = tempdir().unwrap();
        let src_path = temp_dir.path().join("source.txt");
        let dest_path = temp_dir.path().join("dest.txt");
        
        let mut file = File::create(&src_path).unwrap();
        file.write_all(b"test content").unwrap();
        
        assert!(copy_file(&src_path, &dest_path).is_ok());
        assert!(dest_path.exists());
        
        let content = fs::read_to_string(&dest_path).unwrap();
        assert_eq!(content, "test content");
    }
    
    #[test]
    fn test_file_operation_enum() {
        let op1 = FileOperation::Create;
        let op2 = FileOperation::Move { 
            from: "old.txt".to_string(), 
            to: "new.txt".to_string() 
        };
        
        assert_eq!(op1, FileOperation::Create);
        assert!(matches!(op2, FileOperation::Move { .. }));
    }
}