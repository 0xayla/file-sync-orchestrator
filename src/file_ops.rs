use std::fs;
use std::path::Path;
use std::io::{self, Read, Write};
use crate::error::SyncError;
use crate::metadata::FileMetadata;

pub fn copy_file(src: &Path, dest: &Path) -> Result<(), SyncError> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| match e.kind() {
                io::ErrorKind::PermissionDenied => {
                    SyncError::PermissionDenied(format!(
                        "Cannot create directory {}: {}", 
                        parent.display(), e
                    ))
                }
                _ => SyncError::IoError(e)
            })?
    }
    
    match fs::copy(src, dest) {
        Ok(_) => Ok(()),
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => {
                Err(SyncError::PermissionDenied(format!(
                    "Cannot copy file from {} to {}: {}",
                    src.display(),
                    dest.display(),
                    e
                )))
            }
            io::ErrorKind::NotFound => {
                Err(SyncError::FileNotFound(format!(
                    "Source file not found: {}",
                    src.display()
                )))
            }
            _ => Err(SyncError::IoError(e))
        }
    }
}

pub fn move_file(src: &Path, dest: &Path) -> Result<(), SyncError> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| match e.kind() {
                io::ErrorKind::PermissionDenied => {
                    SyncError::PermissionDenied(format!(
                        "Cannot create directory {}: {}", 
                        parent.display(), e
                    ))
                }
                _ => SyncError::IoError(e)
            })?
    }
    
    match fs::rename(src, dest) {
        Ok(_) => Ok(()),
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => {
                Err(SyncError::PermissionDenied(format!(
                    "Cannot move file from {} to {}: {}",
                    src.display(),
                    dest.display(),
                    e
                )))
            }
            io::ErrorKind::NotFound => {
                Err(SyncError::FileNotFound(format!(
                    "Source file not found: {}",
                    src.display()
                )))
            }
            _ => Err(SyncError::IoError(e))
        }
    }
}

pub fn delete_file(path: &Path) -> Result<(), SyncError> {
    match fs::remove_file(path) {
        Ok(_) => Ok(()),
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => {
                Err(SyncError::PermissionDenied(format!(
                    "Cannot delete file {}: {}",
                    path.display(),
                    e
                )))
            }
            io::ErrorKind::NotFound => {
                // File already doesn't exist, consider it success
                Ok(())
            }
            _ => Err(SyncError::IoError(e))
        }
    }
}

pub fn read_file_content(path: &Path) -> Result<Vec<u8>, SyncError> {
    match fs::read(path) {
        Ok(content) => Ok(content),
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => {
                Err(SyncError::PermissionDenied(format!(
                    "Cannot read file {}: {}",
                    path.display(),
                    e
                )))
            }
            io::ErrorKind::NotFound => {
                Err(SyncError::FileNotFound(format!(
                    "File not found: {}",
                    path.display()
                )))
            }
            _ => Err(SyncError::IoError(e))
        }
    }
}

pub fn write_file_content(path: &Path, content: &[u8]) -> Result<(), SyncError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| match e.kind() {
                io::ErrorKind::PermissionDenied => {
                    SyncError::PermissionDenied(format!(
                        "Cannot create directory {}: {}", 
                        parent.display(), e
                    ))
                }
                _ => SyncError::IoError(e)
            })?
    }
    
    match fs::write(path, content) {
        Ok(_) => Ok(()),
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => {
                Err(SyncError::PermissionDenied(format!(
                    "Cannot write to file {}: {}",
                    path.display(),
                    e
                )))
            }
            _ => Err(SyncError::IoError(e))
        }
    }
}

pub fn ensure_directory_exists(path: &Path) -> Result<(), SyncError> {
    if path.exists() {
        if !path.is_dir() {
            return Err(SyncError::InvalidPath(format!(
                "Path exists but is not a directory: {}",
                path.display()
            )));
        }
        return Ok(());
    }
    
    match fs::create_dir_all(path) {
        Ok(_) => Ok(()),
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => {
                Err(SyncError::PermissionDenied(format!(
                    "Cannot create directory {}: {}",
                    path.display(),
                    e
                )))
            }
            _ => Err(SyncError::IoError(e))
        }
    }
}

pub fn get_file_metadata(path: &Path) -> Result<FileMetadata, SyncError> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(FileMetadata::from_std_metadata(&metadata, path)?),
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => {
                Err(SyncError::PermissionDenied(format!(
                    "Cannot access metadata for {}: {}",
                    path.display(),
                    e
                )))
            }
            io::ErrorKind::NotFound => {
                Err(SyncError::FileNotFound(format!(
                    "File not found: {}",
                    path.display()
                )))
            }
            _ => Err(SyncError::IoError(e))
        }
    }
}

pub fn set_file_permissions(path: &Path, readonly: bool) -> Result<(), SyncError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        
        let metadata = match fs::metadata(path) {
            Ok(m) => m,
            Err(e) => return match e.kind() {
                io::ErrorKind::PermissionDenied => {
                    Err(SyncError::PermissionDenied(format!(
                        "Cannot access permissions for {}: {}",
                        path.display(),
                        e
                    )))
                }
                _ => Err(SyncError::IoError(e))
            }
        };
        
        let mut permissions = metadata.permissions();
        let current_mode = permissions.mode();
        
        let new_mode = if readonly {
            current_mode & !0o200 // Remove write permission
        } else {
            current_mode | 0o200 // Add write permission
        };
        
        permissions.set_mode(new_mode);
        
        match fs::set_permissions(path, permissions) {
            Ok(_) => Ok(()),
            Err(e) => match e.kind() {
                io::ErrorKind::PermissionDenied => {
                    Err(SyncError::PermissionDenied(format!(
                        "Cannot set permissions for {}: {}",
                        path.display(),
                        e
                    )))
                }
                _ => Err(SyncError::IoError(e))
            }
        }
    }
    
    #[cfg(windows)]
    {
        let metadata = match fs::metadata(path) {
            Ok(m) => m,
            Err(e) => return match e.kind() {
                io::ErrorKind::PermissionDenied => {
                    Err(SyncError::PermissionDenied(format!(
                        "Cannot access permissions for {}: {}",
                        path.display(),
                        e
                    )))
                }
                _ => Err(SyncError::IoError(e))
            }
        };
        
        let mut permissions = metadata.permissions();
        permissions.set_readonly(readonly);
        
        match fs::set_permissions(path, permissions) {
            Ok(_) => Ok(()),
            Err(e) => match e.kind() {
                io::ErrorKind::PermissionDenied => {
                    Err(SyncError::PermissionDenied(format!(
                        "Cannot set permissions for {}: {}",
                        path.display(),
                        e
                    )))
                }
                _ => Err(SyncError::IoError(e))
            }
        }
    }
}