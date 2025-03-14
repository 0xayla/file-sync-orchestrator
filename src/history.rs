use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use serde::{Deserialize, Serialize};
use crate::error::SyncResult;
use crate::metadata::FileMetadata;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp: SystemTime,
    pub operation: SyncOperation,
    pub file_path: PathBuf,
    pub metadata: Option<FileMetadata>,
    pub backup_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SyncOperation {
    Create,
    Update,
    Delete,
    ConflictResolve,
}

#[derive(Debug)]
pub struct SyncHistory {
    entries: Vec<HistoryEntry>,
    backup_dir: PathBuf,
    max_entries: usize,
}

impl SyncHistory {
    pub fn new(backup_dir: PathBuf, max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            backup_dir,
            max_entries,
        }
    }

    pub fn record_operation(
        &mut self,
        operation: SyncOperation,
        file_path: PathBuf,
        metadata: Option<FileMetadata>,
        backup_path: Option<PathBuf>,
    ) {
        let entry = HistoryEntry {
            timestamp: SystemTime::now(),
            operation,
            file_path,
            metadata,
            backup_path,
        };

        self.entries.push(entry);

        // Limit history size
        if self.entries.len() > self.max_entries {
            self.entries.remove(0);
        }
    }

    pub fn get_recent_entries(&self, count: usize) -> &[HistoryEntry] {
        let start = self.entries.len().saturating_sub(count);
        &self.entries[start..]
    }

    pub fn get_file_history(&self, file_path: &Path) -> Vec<&HistoryEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.file_path == file_path)
            .collect()
    }

    pub fn can_rollback(&self, file_path: &Path) -> bool {
        self.get_file_history(file_path)
            .iter()
            .any(|entry| entry.backup_path.is_some())
    }

    pub fn get_rollback_path(&self, file_path: &Path) -> Option<&PathBuf> {
        self.get_file_history(file_path)
            .iter()
            .rev()
            .find_map(|entry| entry.backup_path.as_ref())
    }

    pub fn clear_old_entries(&mut self, older_than: SystemTime) {
        self.entries.retain(|entry| entry.timestamp >= older_than);
    }

    pub fn export_history(&self) -> SyncResult<String> {
        serde_json::to_string_pretty(&self.entries)
            .map_err(|e| crate::error::SyncError::SerializationError(e.to_string()))
    }

    pub fn import_history(&mut self, json_data: &str) -> SyncResult<()> {
        let entries: Vec<HistoryEntry> = serde_json::from_str(json_data)
            .map_err(|e| crate::error::SyncError::SerializationError(e.to_string()))?;
        
        self.entries = entries;
        Ok(())
    }

    pub fn get_statistics(&self) -> HistoryStats {
        let mut stats = HistoryStats::default();
        
        for entry in &self.entries {
            match entry.operation {
                SyncOperation::Create => stats.creates += 1,
                SyncOperation::Update => stats.updates += 1,
                SyncOperation::Delete => stats.deletes += 1,
                SyncOperation::ConflictResolve => stats.conflicts += 1,
            }
        }

        stats.total_operations = self.entries.len();
        stats
    }
}

#[derive(Debug, Default)]
pub struct HistoryStats {
    pub total_operations: usize,
    pub creates: usize,
    pub updates: usize,
    pub deletes: usize,
    pub conflicts: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_record_operation() {
        let mut history = SyncHistory::new(PathBuf::from("/tmp/backup"), 10);
        let file_path = PathBuf::from("/test/file.txt");
        
        history.record_operation(
            SyncOperation::Create,
            file_path.clone(),
            None,
            None,
        );

        assert_eq!(history.entries.len(), 1);
        assert_eq!(history.entries[0].file_path, file_path);
    }

    #[test]
    fn test_max_entries_limit() {
        let mut history = SyncHistory::new(PathBuf::from("/tmp/backup"), 2);
        
        for i in 0..5 {
            history.record_operation(
                SyncOperation::Create,
                PathBuf::from(format!("/test/file{}.txt", i)),
                None,
                None,
            );
        }

        assert_eq!(history.entries.len(), 2);
    }

    #[test]
    fn test_file_history() {
        let mut history = SyncHistory::new(PathBuf::from("/tmp/backup"), 10);
        let file_path = PathBuf::from("/test/file.txt");
        
        history.record_operation(
            SyncOperation::Create,
            file_path.clone(),
            None,
            None,
        );
        
        history.record_operation(
            SyncOperation::Update,
            file_path.clone(),
            None,
            Some(PathBuf::from("/backup/file.txt")),
        );

        let file_history = history.get_file_history(&file_path);
        assert_eq!(file_history.len(), 2);
        assert!(history.can_rollback(&file_path));
    }
}