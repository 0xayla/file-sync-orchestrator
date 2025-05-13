//! Automatic recovery and retry logic for failed sync operations

use crate::error::{SyncError, Result};
use crate::metadata::FileMetadata;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tokio::time::sleep;
use tracing::{info, warn, error};

/// Recovery strategy for failed operations
#[derive(Debug, Clone)]
pub enum RecoveryStrategy {
    /// Immediate retry without delay
    Immediate,
    /// Exponential backoff with maximum delay
    ExponentialBackoff { max_delay: Duration },
    /// Fixed delay between retries
    FixedDelay(Duration),
    /// Custom retry logic
    Custom(fn(u32) -> Duration),
}

/// Configuration for recovery operations
#[derive(Debug, Clone)]
pub struct RecoveryConfig {
    pub max_retries: u32,
    pub strategy: RecoveryStrategy,
    pub timeout: Duration,
    pub enable_recovery: bool,
}

impl Default for RecoveryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            strategy: RecoveryStrategy::ExponentialBackoff {
                max_delay: Duration::from_secs(60),
            },
            timeout: Duration::from_secs(300),
            enable_recovery: true,
        }
    }
}

/// Represents a failed operation that can be retried
#[derive(Debug, Clone)]
pub struct FailedOperation {
    pub id: String,
    pub operation_type: OperationType,
    pub source_path: PathBuf,
    pub target_path: Option<PathBuf>,
    pub metadata: Option<FileMetadata>,
    pub error: String,
    pub attempt_count: u32,
    pub last_attempt: Instant,
    pub created_at: Instant,
}

/// Types of operations that can fail and be retried
#[derive(Debug, Clone, PartialEq)]
pub enum OperationType {
    Copy,
    Move,
    Delete,
    CreateDirectory,
    UpdateMetadata,
    ConflictResolution,
}

/// Recovery manager for handling failed sync operations
pub struct RecoveryManager {
    config: RecoveryConfig,
    failed_operations: Vec<FailedOperation>,
}

impl RecoveryManager {
    /// Create a new recovery manager with the given configuration
    pub fn new(config: RecoveryConfig) -> Self {
        Self {
            config,
            failed_operations: Vec::new(),
        }
    }

    /// Add a failed operation to the recovery queue
    pub fn add_failed_operation(
        &mut self,
        operation_type: OperationType,
        source_path: PathBuf,
        target_path: Option<PathBuf>,
        metadata: Option<FileMetadata>,
        error: SyncError,
    ) {
        if !self.config.enable_recovery {
            return;
        }

        let operation = FailedOperation {
            id: uuid::Uuid::new_v4().to_string(),
            operation_type,
            source_path,
            target_path,
            metadata,
            error: error.to_string(),
            attempt_count: 1,
            last_attempt: Instant::now(),
            created_at: Instant::now(),
        };

        self.failed_operations.push(operation);
        info!("Added failed operation to recovery queue: {}", operation.id);
    }

    /// Process all pending recovery operations
    pub async fn process_recoveries(&mut self) -> Result<Vec<String>> {
        if !self.config.enable_recovery || self.failed_operations.is_empty() {
            return Ok(Vec::new());
        }

        let mut recovered = Vec::new();
        let mut remaining = Vec::new();

        for mut operation in std::mem::take(&mut self.failed_operations) {
            // Check if operation has timed out
            if operation.created_at.elapsed() > self.config.timeout {
                warn!("Operation {} timed out, removing from recovery queue", operation.id);
                continue;
            }

            // Check if we've exceeded max retries
            if operation.attempt_count > self.config.max_retries {
                error!("Operation {} exceeded max retries ({}), removing from recovery queue", 
                      operation.id, self.config.max_retries);
                continue;
            }

            // Calculate delay based on strategy
            let delay = self.calculate_delay(&operation);
            
            // Check if enough time has passed since last attempt
            if operation.last_attempt.elapsed() < delay {
                remaining.push(operation);
                continue;
            }

            // Attempt recovery
            match self.retry_operation(&mut operation).await {
                Ok(()) => {
                    info!("Successfully recovered operation: {}", operation.id);
                    recovered.push(operation.id);
                }
                Err(e) => {
                    warn!("Recovery attempt failed for operation {}: {}", operation.id, e);
                    operation.attempt_count += 1;
                    operation.last_attempt = Instant::now();
                    remaining.push(operation);
                }
            }
        }

        self.failed_operations = remaining;
        Ok(recovered)
    }

    /// Calculate delay before next retry attempt
    fn calculate_delay(&self, operation: &FailedOperation) -> Duration {
        match &self.config.strategy {
            RecoveryStrategy::Immediate => Duration::from_secs(0),
            RecoveryStrategy::ExponentialBackoff { max_delay } => {
                let base_delay = Duration::from_secs(2);
                let exponential = base_delay.as_secs() * 2_u64.pow(operation.attempt_count - 1);
                let capped = std::cmp::min(exponential, max_delay.as_secs());
                Duration::from_secs(capped)
            }
            RecoveryStrategy::FixedDelay(delay) => *delay,
            RecoveryStrategy::Custom(f) => f(operation.attempt_count),
        }
    }

    /// Retry a failed operation
    async fn retry_operation(&self, operation: &mut FailedOperation) -> Result<()> {
        info!("Retrying operation {} (attempt {})", operation.id, operation.attempt_count + 1);

        match operation.operation_type {
            OperationType::Copy => {
                if let Some(target) = &operation.target_path {
                    crate::file_ops::copy_file(&operation.source_path, target).await?
                } else {
                    return Err(SyncError::InvalidPath("Missing target path for copy operation".to_string()));
                }
            }
            OperationType::Move => {
                if let Some(target) = &operation.target_path {
                    crate::file_ops::move_file(&operation.source_path, target).await?
                } else {
                    return Err(SyncError::InvalidPath("Missing target path for move operation".to_string()));
                }
            }
            OperationType::Delete => {
                crate::file_ops::delete_file(&operation.source_path).await?
            }
            OperationType::CreateDirectory => {
                crate::file_ops::create_directory(&operation.source_path).await?
            }
            OperationType::UpdateMetadata => {
                if let Some(metadata) = &operation.metadata {
                    crate::file_ops::update_metadata(&operation.source_path, metadata).await?
                } else {
                    return Err(SyncError::InvalidOperation("Missing metadata for update operation".to_string()));
                }
            }
            OperationType::ConflictResolution => {
                // This would need to integrate with the conflict resolution system
                return Err(SyncError::NotImplemented("Conflict resolution retry not implemented".to_string()));
            }
        }

        Ok(())
    }

    /// Get statistics about pending recovery operations
    pub fn get_recovery_stats(&self) -> RecoveryStats {
        let mut stats = RecoveryStats::default();
        
        for operation in &self.failed_operations {
            stats.total_pending += 1;
            
            match operation.operation_type {
                OperationType::Copy => stats.copy_operations += 1,
                OperationType::Move => stats.move_operations += 1,
                OperationType::Delete => stats.delete_operations += 1,
                OperationType::CreateDirectory => stats.create_directory_operations += 1,
                OperationType::UpdateMetadata => stats.update_metadata_operations += 1,
                OperationType::ConflictResolution => stats.conflict_resolution_operations += 1,
            }
            
            if operation.attempt_count > 1 {
                stats.retry_operations += 1;
            }
        }
        
        stats
    }

    /// Clear all pending recovery operations
    pub fn clear_all(&mut self) {
        let count = self.failed_operations.len();
        self.failed_operations.clear();
        info!("Cleared {} pending recovery operations", count);
    }

    /// Remove operations older than the specified duration
    pub fn cleanup_old_operations(&mut self, max_age: Duration) {
        let initial_count = self.failed_operations.len();
        let now = Instant::now();
        
        self.failed_operations.retain(|op| {
            now.duration_since(op.created_at) <= max_age
        });
        
        let removed = initial_count - self.failed_operations.len();
        if removed > 0 {
            info!("Cleaned up {} old recovery operations", removed);
        }
    }
}

/// Statistics about pending recovery operations
#[derive(Debug, Default)]
pub struct RecoveryStats {
    pub total_pending: usize,
    pub retry_operations: usize,
    pub copy_operations: usize,
    pub move_operations: usize,
    pub delete_operations: usize,
    pub create_directory_operations: usize,
    pub update_metadata_operations: usize,
    pub conflict_resolution_operations: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_recovery_manager_creation() {
        let config = RecoveryConfig::default();
        let manager = RecoveryManager::new(config);
        
        let stats = manager.get_recovery_stats();
        assert_eq!(stats.total_pending, 0);
    }

    #[test]
    fn test_delay_calculation() {
        let config = RecoveryConfig {
            strategy: RecoveryStrategy::ExponentialBackoff {
                max_delay: Duration::from_secs(60),
            },
            ..Default::default()
        };
        let manager = RecoveryManager::new(config);
        
        let operation = FailedOperation {
            id: "test".to_string(),
            operation_type: OperationType::Copy,
            source_path: PathBuf::from("/test"),
            target_path: None,
            metadata: None,
            error: "test error".to_string(),
            attempt_count: 2,
            last_attempt: Instant::now(),
            created_at: Instant::now(),
        };
        
        let delay = manager.calculate_delay(&operation);
        assert_eq!(delay, Duration::from_secs(4)); // 2^(2-1) * 2 = 4
    }
}