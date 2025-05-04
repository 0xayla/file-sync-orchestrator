use crate::conflict::{ConflictResolver, ConflictStrategy};
use crate::error::SyncError;
use crate::file_ops::FileOperations;
use crate::metadata::FileMetadata;
use crate::patterns::PatternMatcher;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum SyncDirection {
    Unidirectional,
    Bidirectional,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SyncAction {
    Copy { from: PathBuf, to: PathBuf },
    Update { from: PathBuf, to: PathBuf },
    Delete { path: PathBuf },
    Skip { path: PathBuf, reason: String },
}

#[derive(Debug, Clone)]
pub struct SyncPair {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub direction: SyncDirection,
}

pub struct SyncEngine {
    pattern_matcher: PatternMatcher,
    conflict_resolver: ConflictResolver,
    file_ops: FileOperations,
    sync_pairs: Vec<SyncPair>,
}

impl SyncEngine {
    pub fn new(
        pattern_matcher: PatternMatcher,
        conflict_resolver: ConflictResolver,
        file_ops: FileOperations,
    ) -> Self {
        Self {
            pattern_matcher,
            conflict_resolver,
            file_ops,
            sync_pairs: Vec::new(),
        }
    }

    pub fn add_sync_pair(&mut self, pair: SyncPair) {
        self.sync_pairs.push(pair);
    }

    pub fn sync_all(&mut self) -> Result<Vec<SyncAction>, SyncError> {
        let mut actions = Vec::new();
        
        for pair in &self.sync_pairs {
            let pair_actions = self.sync_pair(pair)?;
            actions.extend(pair_actions);
        }
        
        Ok(actions)
    }

    pub fn sync_pair(&mut self, pair: &SyncPair) -> Result<Vec<SyncAction>, SyncError> {
        match pair.direction {
            SyncDirection::Unidirectional => {
                self.sync_unidirectional(&pair.source, &pair.destination)
            }
            SyncDirection::Bidirectional => {
                self.sync_bidirectional(&pair.source, &pair.destination)
            }
        }
    }

    fn sync_unidirectional(
        &mut self,
        source: &Path,
        destination: &Path,
    ) -> Result<Vec<SyncAction>, SyncError> {
        let mut actions = Vec::new();
        
        if !source.exists() {
            return Err(SyncError::PathNotFound(source.to_path_buf()));
        }

        let source_files = self.scan_directory(source)?;
        let dest_files = if destination.exists() {
            self.scan_directory(destination)?
        } else {
            HashMap::new()
        };

        // Process files from source
        for (rel_path, source_meta) in source_files {
            if !self.pattern_matcher.matches(&rel_path) {
                actions.push(SyncAction::Skip {
                    path: rel_path.clone(),
                    reason: "Pattern excluded".to_string(),
                });
                continue;
            }

            let source_path = source.join(&rel_path);
            let dest_path = destination.join(&rel_path);

            match dest_files.get(&rel_path) {
                Some(dest_meta) => {
                    if source_meta.modified > dest_meta.modified {
                        actions.push(SyncAction::Update {
                            from: source_path,
                            to: dest_path,
                        });
                    }
                }
                None => {
                    actions.push(SyncAction::Copy {
                        from: source_path,
                        to: dest_path,
                    });
                }
            }
        }

        Ok(actions)
    }

    fn sync_bidirectional(
        &mut self,
        path_a: &Path,
        path_b: &Path,
    ) -> Result<Vec<SyncAction>, SyncError> {
        let mut actions = Vec::new();
        
        if !path_a.exists() || !path_b.exists() {
            return Err(SyncError::PathNotFound(
                if !path_a.exists() { path_a.to_path_buf() } else { path_b.to_path_buf() }
            ));
        }

        let files_a = self.scan_directory(path_a)?;
        let files_b = self.scan_directory(path_b)?;

        // Collect all unique file paths
        let mut all_paths: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
        all_paths.extend(files_a.keys().cloned());
        all_paths.extend(files_b.keys().cloned());

        for rel_path in all_paths {
            if !self.pattern_matcher.matches(&rel_path) {
                actions.push(SyncAction::Skip {
                    path: rel_path.clone(),
                    reason: "Pattern excluded".to_string(),
                });
                continue;
            }

            let path_a_full = path_a.join(&rel_path);
            let path_b_full = path_b.join(&rel_path);

            match (files_a.get(&rel_path), files_b.get(&rel_path)) {
                (Some(meta_a), Some(meta_b)) => {
                    // Both files exist - check for conflicts
                    if meta_a.modified > meta_b.modified {
                        actions.push(SyncAction::Update {
                            from: path_a_full,
                            to: path_b_full,
                        });
                    } else if meta_b.modified > meta_a.modified {
                        actions.push(SyncAction::Update {
                            from: path_b_full,
                            to: path_a_full,
                        });
                    }
                    // If timestamps are equal, no action needed
                }
                (Some(_), None) => {
                    // File exists in A but not B - copy to B
                    actions.push(SyncAction::Copy {
                        from: path_a_full,
                        to: path_b_full,
                    });
                }
                (None, Some(_)) => {
                    // File exists in B but not A - copy to A
                    actions.push(SyncAction::Copy {
                        from: path_b_full,
                        to: path_a_full,
                    });
                }
                (None, None) => {
                    // This shouldn't happen as we collected paths from both directories
                    continue;
                }
            }
        }

        Ok(actions)
    }

    pub fn execute_actions(&mut self, actions: &[SyncAction]) -> Result<(), SyncError> {
        for action in actions {
            match action {
                SyncAction::Copy { from, to } => {
                    if let Some(parent) = to.parent() {
                        self.file_ops.create_dir_all(parent)?;
                    }
                    self.file_ops.copy_file(from, to)?;
                }
                SyncAction::Update { from, to } => {
                    if let Some(parent) = to.parent() {
                        self.file_ops.create_dir_all(parent)?;
                    }
                    self.file_ops.copy_file(from, to)?;
                }
                SyncAction::Delete { path } => {
                    if path.is_file() {
                        self.file_ops.remove_file(path)?;
                    } else {
                        self.file_ops.remove_dir_all(path)?;
                    }
                }
                SyncAction::Skip { .. } => {
                    // No action needed for skipped files
                }
            }
        }
        Ok(())
    }

    fn scan_directory(&self, dir: &Path) -> Result<HashMap<PathBuf, FileMetadata>, SyncError> {
        let mut files = HashMap::new();
        
        for entry in walkdir::WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let abs_path = entry.path();
                let rel_path = abs_path.strip_prefix(dir)
                    .map_err(|_| SyncError::InvalidPath(abs_path.to_path_buf()))?
                    .to_path_buf();
                
                let metadata = FileMetadata::from_path(abs_path)?;
                files.insert(rel_path, metadata);
            }
        }
        
        Ok(files)
    }

    pub fn get_sync_pairs(&self) -> &[SyncPair] {
        &self.sync_pairs
    }

    pub fn remove_sync_pair(&mut self, index: usize) -> Option<SyncPair> {
        if index < self.sync_pairs.len() {
            Some(self.sync_pairs.remove(index))
        } else {
            None
        }
    }
}