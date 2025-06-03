use crate::error::SyncError;
use crate::metadata::FileMetadata;
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::fs;
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq)]
pub enum ConflictType {
    Modified,
    Deleted,
    Created,
    TypeChanged,
}

#[derive(Debug, Clone)]
pub struct Conflict {
    pub path: PathBuf,
    pub conflict_type: ConflictType,
    pub local_metadata: Option<FileMetadata>,
    pub remote_metadata: Option<FileMetadata>,
    pub detected_at: SystemTime,
}

#[derive(Debug, Clone)]
pub enum ResolutionStrategy {
    UseLocal,
    UseRemote,
    Merge,
    Skip,
    Prompt,
}

#[derive(Debug)]
pub struct ConflictResolver {
    strategy: ResolutionStrategy,
}

impl ConflictResolver {
    pub fn new(strategy: ResolutionStrategy) -> Self {
        Self { strategy }
    }

    pub fn detect_conflicts(
        &self,
        local_files: &HashMap<PathBuf, FileMetadata>,
        remote_files: &HashMap<PathBuf, FileMetadata>,
    ) -> Result<Vec<Conflict>, SyncError> {
        let mut conflicts = Vec::new();
        let mut all_paths = std::collections::HashSet::new();
        
        // Collect all unique paths
        all_paths.extend(local_files.keys());
        all_paths.extend(remote_files.keys());
        
        for path in all_paths {
            if let Some(conflict) = self.check_path_conflict(path, local_files, remote_files)? {
                conflicts.push(conflict);
            }
        }
        
        Ok(conflicts)
    }
    
    fn check_path_conflict(
        &self,
        path: &Path,
        local_files: &HashMap<PathBuf, FileMetadata>,
        remote_files: &HashMap<PathBuf, FileMetadata>,
    ) -> Result<Option<Conflict>, SyncError> {
        let local_meta = local_files.get(path);
        let remote_meta = remote_files.get(path);
        
        match (local_meta, remote_meta) {
            (Some(local), Some(remote)) => {
                // Handle symlinks safely to prevent panics
                if local.is_symlink() || remote.is_symlink() {
                    // For symlinks, compare target paths if available
                    match (self.safe_read_symlink(&local.path), self.safe_read_symlink(&remote.path)) {
                        (Ok(local_target), Ok(remote_target)) => {
                            if local_target != remote_target {
                                return Ok(Some(Conflict {
                                    path: path.to_path_buf(),
                                    conflict_type: ConflictType::Modified,
                                    local_metadata: Some(local.clone()),
                                    remote_metadata: Some(remote.clone()),
                                    detected_at: SystemTime::now(),
                                }));
                            }
                        }
                        _ => {
                            // If we can't read symlink targets, treat as conflict
                            return Ok(Some(Conflict {
                                path: path.to_path_buf(),
                                conflict_type: ConflictType::TypeChanged,
                                local_metadata: Some(local.clone()),
                                remote_metadata: Some(remote.clone()),
                                detected_at: SystemTime::now(),
                            }));
                        }
                    }
                } else if local.is_dir() != remote.is_dir() {
                    return Ok(Some(Conflict {
                        path: path.to_path_buf(),
                        conflict_type: ConflictType::TypeChanged,
                        local_metadata: Some(local.clone()),
                        remote_metadata: Some(remote.clone()),
                        detected_at: SystemTime::now(),
                    }));
                } else if !local.is_dir() && local.hash != remote.hash {
                    return Ok(Some(Conflict {
                        path: path.to_path_buf(),
                        conflict_type: ConflictType::Modified,
                        local_metadata: Some(local.clone()),
                        remote_metadata: Some(remote.clone()),
                        detected_at: SystemTime::now(),
                    }));
                }
            }
            (Some(local), None) => {
                return Ok(Some(Conflict {
                    path: path.to_path_buf(),
                    conflict_type: ConflictType::Deleted,
                    local_metadata: Some(local.clone()),
                    remote_metadata: None,
                    detected_at: SystemTime::now(),
                }));
            }
            (None, Some(remote)) => {
                return Ok(Some(Conflict {
                    path: path.to_path_buf(),
                    conflict_type: ConflictType::Created,
                    local_metadata: None,
                    remote_metadata: Some(remote.clone()),
                    detected_at: SystemTime::now(),
                }));
            }
            (None, None) => {}
        }
        
        Ok(None)
    }
    
    fn safe_read_symlink(&self, path: &Path) -> Result<PathBuf, std::io::Error> {
        if !path.is_symlink() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Path is not a symlink",
            ));
        }
        
        match fs::read_link(path) {
            Ok(target) => Ok(target),
            Err(e) => {
                eprintln!("Warning: Failed to read symlink {}: {}", path.display(), e);
                Err(e)
            }
        }
    }
    
    pub fn resolve_conflict(&self, conflict: &Conflict) -> Result<ResolutionStrategy, SyncError> {
        match &self.strategy {
            ResolutionStrategy::UseLocal => Ok(ResolutionStrategy::UseLocal),
            ResolutionStrategy::UseRemote => Ok(ResolutionStrategy::UseRemote),
            ResolutionStrategy::Merge => {
                // Only merge regular files, use remote for others
                if let (Some(local), Some(remote)) = (&conflict.local_metadata, &conflict.remote_metadata) {
                    if !local.is_dir() && !remote.is_dir() && !local.is_symlink() && !remote.is_symlink() {
                        Ok(ResolutionStrategy::Merge)
                    } else {
                        Ok(ResolutionStrategy::UseRemote)
                    }
                } else {
                    Ok(ResolutionStrategy::UseRemote)
                }
            }
            ResolutionStrategy::Skip => Ok(ResolutionStrategy::Skip),
            ResolutionStrategy::Prompt => {
                // For now, default to UseRemote when prompting is requested
                // TODO: Implement interactive prompting
                Ok(ResolutionStrategy::UseRemote)
            }
        }
    }
    
    pub fn set_strategy(&mut self, strategy: ResolutionStrategy) {
        self.strategy = strategy;
    }
}