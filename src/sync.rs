use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock, Semaphore};
use crate::error::SyncError;
use crate::config::SyncConfig;
use crate::conflict::{ConflictResolver, ConflictResolution};
use crate::file_ops::FileOperations;
use crate::metadata::FileMetadata;
use crate::watcher::FileEvent;
use crate::progress::ProgressReporter;

#[derive(Debug, Clone)]
pub struct SyncOperation {
    pub source_path: PathBuf,
    pub dest_path: PathBuf,
    pub operation_type: OperationType,
    pub metadata: Option<FileMetadata>,
}

#[derive(Debug, Clone)]
pub enum OperationType {
    Copy,
    Update,
    Delete,
    CreateDirectory,
}

#[derive(Debug)]
struct SyncState {
    active_operations: HashMap<PathBuf, OperationType>,
    last_sync_times: HashMap<PathBuf, std::time::SystemTime>,
}

impl SyncState {
    fn new() -> Self {
        Self {
            active_operations: HashMap::new(),
            last_sync_times: HashMap::new(),
        }
    }

    fn is_operation_active(&self, path: &Path) -> bool {
        self.active_operations.contains_key(path)
    }

    fn start_operation(&mut self, path: PathBuf, op_type: OperationType) {
        self.active_operations.insert(path, op_type);
    }

    fn complete_operation(&mut self, path: &Path) {
        self.active_operations.remove(path);
        self.last_sync_times.insert(path.to_path_buf(), std::time::SystemTime::now());
    }
}

pub struct FileSynchronizer {
    config: Arc<SyncConfig>,
    conflict_resolver: Arc<ConflictResolver>,
    file_ops: Arc<FileOperations>,
    state: Arc<Mutex<SyncState>>,
    operation_semaphore: Arc<Semaphore>,
    progress_reporter: Arc<Mutex<ProgressReporter>>,
}

impl FileSynchronizer {
    pub fn new(
        config: SyncConfig,
        conflict_resolver: ConflictResolver,
        file_ops: FileOperations,
    ) -> Self {
        let max_concurrent = config.max_concurrent_operations.unwrap_or(10);
        
        Self {
            config: Arc::new(config),
            conflict_resolver: Arc::new(conflict_resolver),
            file_ops: Arc::new(file_ops),
            state: Arc::new(Mutex::new(SyncState::new())),
            operation_semaphore: Arc::new(Semaphore::new(max_concurrent)),
            progress_reporter: Arc::new(Mutex::new(ProgressReporter::new())),
        }
    }

    pub async fn process_events(&self, events: Vec<FileEvent>) -> Result<Vec<SyncOperation>, SyncError> {
        let mut sync_operations = Vec::new();
        let mut tasks = Vec::new();

        for event in events {
            let state = Arc::clone(&self.state);
            let config = Arc::clone(&self.config);
            let conflict_resolver = Arc::clone(&self.conflict_resolver);
            let file_ops = Arc::clone(&self.file_ops);
            let semaphore = Arc::clone(&self.operation_semaphore);

            let task = tokio::spawn(async move {
                // Acquire semaphore to limit concurrent operations
                let _permit = semaphore.acquire().await.unwrap();
                
                let mut state_guard = state.lock().await;
                
                // Skip if operation is already in progress
                if state_guard.is_operation_active(&event.path) {
                    return Ok(None);
                }

                // Determine destination path
                let relative_path = event.path.strip_prefix(&config.source_dir)
                    .map_err(|e| SyncError::PathError(format!("Invalid source path: {}", e)))?;
                let dest_path = config.dest_dir.join(relative_path);

                // Create sync operation based on event type
                let operation = match &event.kind {
                    crate::watcher::FileEventKind::Created => {
                        state_guard.start_operation(event.path.clone(), OperationType::Copy);
                        
                        Some(SyncOperation {
                            source_path: event.path.clone(),
                            dest_path,
                            operation_type: OperationType::Copy,
                            metadata: Self::get_file_metadata(&event.path, &file_ops).await?,
                        })
                    },
                    crate::watcher::FileEventKind::Modified => {
                        // Check for conflicts before updating
                        if let Some(conflict) = Self::detect_conflict(
                            &event.path, 
                            &dest_path, 
                            &file_ops,
                            &conflict_resolver
                        ).await? {
                            // Handle conflict based on resolution strategy
                            match conflict {
                                ConflictResolution::UseSource => {
                                    state_guard.start_operation(event.path.clone(), OperationType::Update);
                                    Some(SyncOperation {
                                        source_path: event.path.clone(),
                                        dest_path,
                                        operation_type: OperationType::Update,
                                        metadata: Self::get_file_metadata(&event.path, &file_ops).await?,
                                    })
                                },
                                ConflictResolution::UseDestination => None,
                                ConflictResolution::Skip => None,
                                _ => None,
                            }
                        } else {
                            state_guard.start_operation(event.path.clone(), OperationType::Update);
                            Some(SyncOperation {
                                source_path: event.path.clone(),
                                dest_path,
                                operation_type: OperationType::Update,
                                metadata: Self::get_file_metadata(&event.path, &file_ops).await?,
                            })
                        }
                    },
                    crate::watcher::FileEventKind::Deleted => {
                        state_guard.start_operation(event.path.clone(), OperationType::Delete);
                        Some(SyncOperation {
                            source_path: event.path.clone(),
                            dest_path,
                            operation_type: OperationType::Delete,
                            metadata: None,
                        })
                    },
                    _ => None,
                };

                Ok(operation)
            });

            tasks.push(task);
        }

        // Wait for all tasks to complete
        for task in tasks {
            match task.await {
                Ok(Ok(Some(operation))) => sync_operations.push(operation),
                Ok(Ok(None)) => {}, // Operation skipped
                Ok(Err(e)) => return Err(e),
                Err(e) => return Err(SyncError::ThreadError(format!("Task failed: {}", e))),
            }
        }

        Ok(sync_operations)
    }

    pub async fn execute_operation(&self, operation: SyncOperation) -> Result<(), SyncError> {
        let _permit = self.operation_semaphore.acquire().await
            .map_err(|e| SyncError::ThreadError(format!("Failed to acquire semaphore: {}", e)))?;

        let result = match operation.operation_type {
            OperationType::Copy => {
                self.file_ops.copy_file(&operation.source_path, &operation.dest_path).await
            },
            OperationType::Update => {
                self.file_ops.copy_file(&operation.source_path, &operation.dest_path).await
            },
            OperationType::Delete => {
                self.file_ops.delete_file(&operation.dest_path).await
            },
            OperationType::CreateDirectory => {
                self.file_ops.create_directory(&operation.dest_path).await
            },
        };

        // Update state and progress
        let mut state = self.state.lock().await;
        state.complete_operation(&operation.source_path);
        
        let mut progress = self.progress_reporter.lock().await;
        progress.increment_completed();

        result
    }

    async fn get_file_metadata(
        path: &Path, 
        file_ops: &FileOperations
    ) -> Result<Option<FileMetadata>, SyncError> {
        if path.exists() {
            file_ops.get_metadata(path).await.map(Some)
        } else {
            Ok(None)
        }
    }

    async fn detect_conflict(
        source_path: &Path,
        dest_path: &Path,
        file_ops: &FileOperations,
        conflict_resolver: &ConflictResolver,
    ) -> Result<Option<ConflictResolution>, SyncError> {
        if !dest_path.exists() {
            return Ok(None);
        }

        let source_metadata = file_ops.get_metadata(source_path).await?;
        let dest_metadata = file_ops.get_metadata(dest_path).await?;

        conflict_resolver.resolve_conflict(&source_metadata, &dest_metadata).await
    }

    pub async fn get_active_operations_count(&self) -> usize {
        let state = self.state.lock().await;
        state.active_operations.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_sync_operation_concurrency() {
        let temp_dir = TempDir::new().unwrap();
        let source = temp_dir.path().join("source");
        let dest = temp_dir.path().join("dest");
        
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&dest).unwrap();
        
        let config = SyncConfig {
            source_dir: source,
            dest_dir: dest,
            max_concurrent_operations: Some(2),
            ..Default::default()
        };
        
        let conflict_resolver = ConflictResolver::new(config.clone());
        let file_ops = FileOperations::new();
        let synchronizer = FileSynchronizer::new(config, conflict_resolver, file_ops);
        
        assert_eq!(synchronizer.get_active_operations_count().await, 0);
    }
}