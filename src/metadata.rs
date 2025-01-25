use std::fs::{self, Metadata};
use std::path::Path;
use std::time::SystemTime;
use sha2::{Digest, Sha256};
use crate::error::SyncError;

#[derive(Debug, Clone, PartialEq)]
pub struct FileMetadata {
    pub size: u64,
    pub modified: SystemTime,
    pub is_dir: bool,
    pub hash: Option<String>,
}

impl FileMetadata {
    pub fn from_path<P: AsRef<Path>>(path: P) -> Result<Self, SyncError> {
        let metadata = fs::metadata(&path)
            .map_err(|e| SyncError::Io(format!("Failed to read metadata for {:?}: {}", path.as_ref(), e)))?;
        
        let hash = if !metadata.is_dir() {
            Some(Self::calculate_hash(&path)?)
        } else {
            None
        };
        
        Ok(Self {
            size: metadata.len(),
            modified: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            is_dir: metadata.is_dir(),
            hash,
        })
    }
    
    pub fn from_metadata(metadata: &Metadata, hash: Option<String>) -> Self {
        Self {
            size: metadata.len(),
            modified: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            is_dir: metadata.is_dir(),
            hash,
        }
    }
    
    fn calculate_hash<P: AsRef<Path>>(path: P) -> Result<String, SyncError> {
        let contents = fs::read(&path)
            .map_err(|e| SyncError::Io(format!("Failed to read file for hashing: {}", e)))?;
        
        let mut hasher = Sha256::new();
        hasher.update(&contents);
        Ok(format!("{:x}", hasher.finalize()))
    }
    
    pub fn has_changed(&self, other: &Self) -> bool {
        if self.is_dir != other.is_dir {
            return true;
        }
        
        if self.is_dir {
            // For directories, only check modification time
            self.modified != other.modified
        } else {
            // For files, check size, modification time, and hash
            self.size != other.size ||
            self.modified != other.modified ||
            self.hash != other.hash
        }
    }
    
    pub fn is_newer_than(&self, other: &Self) -> bool {
        self.modified > other.modified
    }
}

#[derive(Debug, Clone)]
pub enum ChangeType {
    Created,
    Modified,
    Deleted,
    Unchanged,
}

#[derive(Debug, Clone)]
pub struct FileChange {
    pub path: String,
    pub change_type: ChangeType,
    pub old_metadata: Option<FileMetadata>,
    pub new_metadata: Option<FileMetadata>,
}

impl FileChange {
    pub fn new(path: String, change_type: ChangeType, old: Option<FileMetadata>, new: Option<FileMetadata>) -> Self {
        Self {
            path,
            change_type,
            old_metadata: old,
            new_metadata: new,
        }
    }
    
    pub fn created(path: String, metadata: FileMetadata) -> Self {
        Self::new(path, ChangeType::Created, None, Some(metadata))
    }
    
    pub fn modified(path: String, old: FileMetadata, new: FileMetadata) -> Self {
        Self::new(path, ChangeType::Modified, Some(old), Some(new))
    }
    
    pub fn deleted(path: String, metadata: FileMetadata) -> Self {
        Self::new(path, ChangeType::Deleted, Some(metadata), None)
    }
    
    pub fn unchanged(path: String, metadata: FileMetadata) -> Self {
        Self::new(path, ChangeType::Unchanged, Some(metadata.clone()), Some(metadata))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};
    
    #[test]
    fn test_metadata_comparison() {
        let time1 = SystemTime::UNIX_EPOCH;
        let time2 = time1 + Duration::from_secs(10);
        
        let meta1 = FileMetadata {
            size: 100,
            modified: time1,
            is_dir: false,
            hash: Some("hash1".to_string()),
        };
        
        let meta2 = FileMetadata {
            size: 100,
            modified: time2,
            is_dir: false,
            hash: Some("hash1".to_string()),
        };
        
        assert!(meta1.has_changed(&meta2));
        assert!(meta2.is_newer_than(&meta1));
    }
    
    #[test]
    fn test_directory_metadata() {
        let time1 = SystemTime::UNIX_EPOCH;
        let time2 = time1 + Duration::from_secs(10);
        
        let dir1 = FileMetadata {
            size: 0,
            modified: time1,
            is_dir: true,
            hash: None,
        };
        
        let dir2 = FileMetadata {
            size: 0,
            modified: time2,
            is_dir: true,
            hash: None,
        };
        
        assert!(dir1.has_changed(&dir2));
        assert!(dir2.is_newer_than(&dir1));
    }
}