use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use notify::{Watcher, RecommendedWatcher, RecursiveMode, Event, EventKind};
use crate::error::SyncError;
use crate::patterns::PatternMatcher;

#[derive(Debug, Clone)]
pub enum WatchEvent {
    FileCreated(PathBuf),
    FileModified(PathBuf),
    FileDeleted(PathBuf),
    DirectoryCreated(PathBuf),
    DirectoryDeleted(PathBuf),
}

pub struct DirectoryWatcher {
    watcher: Option<RecommendedWatcher>,
    event_sender: Sender<WatchEvent>,
    pattern_matcher: Arc<PatternMatcher>,
    watched_paths: Arc<Mutex<Vec<PathBuf>>>,
    is_initialized: Arc<Mutex<bool>>,
}

impl DirectoryWatcher {
    pub fn new(
        event_sender: Sender<WatchEvent>,
        pattern_matcher: PatternMatcher,
    ) -> Result<Self, SyncError> {
        Ok(DirectoryWatcher {
            watcher: None,
            event_sender,
            pattern_matcher: Arc::new(pattern_matcher),
            watched_paths: Arc::new(Mutex::new(Vec::new())),
            is_initialized: Arc::new(Mutex::new(false)),
        })
    }

    pub fn add_watch_path<P: AsRef<Path>>(&mut self, path: P) -> Result<(), SyncError> {
        let path = path.as_ref().to_path_buf();
        
        // Wait for initialization to complete
        self.wait_for_initialization()?;
        
        if let Some(ref mut watcher) = self.watcher {
            watcher.watch(&path, RecursiveMode::Recursive)
                .map_err(|e| SyncError::WatchError(format!("Failed to watch path {}: {}", path.display(), e)))?;
            
            let mut watched_paths = self.watched_paths.lock()
                .map_err(|_| SyncError::LockError("Failed to acquire watched_paths lock".to_string()))?;
            watched_paths.push(path);
        }
        
        Ok(())
    }

    pub fn start(&mut self) -> Result<(), SyncError> {
        let event_sender = self.event_sender.clone();
        let pattern_matcher = Arc::clone(&self.pattern_matcher);
        let is_initialized = Arc::clone(&self.is_initialized);
        
        let (tx, rx) = std::sync::mpsc::channel();
        
        let mut watcher = notify::recommended_watcher(move |result: Result<Event, notify::Error>| {
            match result {
                Ok(event) => {
                    if let Err(e) = Self::handle_fs_event(event, &event_sender, &pattern_matcher) {
                        eprintln!("Error handling filesystem event: {}", e);
                    }
                }
                Err(e) => {
                    eprintln!("Filesystem watcher error: {}", e);
                }
            }
        })
        .map_err(|e| SyncError::WatchError(format!("Failed to create watcher: {}", e)))?;
        
        self.watcher = Some(watcher);
        
        // Mark as initialized after watcher is created
        {
            let mut initialized = is_initialized.lock()
                .map_err(|_| SyncError::LockError("Failed to acquire initialization lock".to_string()))?;
            *initialized = true;
        }
        
        Ok(())
    }
    
    fn wait_for_initialization(&self) -> Result<(), SyncError> {
        let mut attempts = 0;
        const MAX_ATTEMPTS: u32 = 100;
        const WAIT_MS: u64 = 10;
        
        while attempts < MAX_ATTEMPTS {
            {
                let initialized = self.is_initialized.lock()
                    .map_err(|_| SyncError::LockError("Failed to acquire initialization lock".to_string()))?;
                if *initialized {
                    return Ok(());
                }
            }
            
            thread::sleep(Duration::from_millis(WAIT_MS));
            attempts += 1;
        }
        
        Err(SyncError::InitializationError("Watcher initialization timeout".to_string()))
    }

    fn handle_fs_event(
        event: Event,
        sender: &Sender<WatchEvent>,
        pattern_matcher: &PatternMatcher,
    ) -> Result<(), SyncError> {
        for path in event.paths {
            if !pattern_matcher.should_include(&path) {
                continue;
            }

            let watch_event = match event.kind {
                EventKind::Create(notify::event::CreateKind::File) => {
                    WatchEvent::FileCreated(path)
                }
                EventKind::Create(notify::event::CreateKind::Folder) => {
                    WatchEvent::DirectoryCreated(path)
                }
                EventKind::Modify(notify::event::ModifyKind::Data(_)) => {
                    WatchEvent::FileModified(path)
                }
                EventKind::Remove(notify::event::RemoveKind::File) => {
                    WatchEvent::FileDeleted(path)
                }
                EventKind::Remove(notify::event::RemoveKind::Folder) => {
                    WatchEvent::DirectoryDeleted(path)
                }
                _ => continue,
            };

            sender.send(watch_event)
                .map_err(|e| SyncError::ChannelError(format!("Failed to send watch event: {}", e)))?;
        }

        Ok(())
    }

    pub fn get_watched_paths(&self) -> Result<Vec<PathBuf>, SyncError> {
        let watched_paths = self.watched_paths.lock()
            .map_err(|_| SyncError::LockError("Failed to acquire watched_paths lock".to_string()))?;
        Ok(watched_paths.clone())
    }
}

impl Drop for DirectoryWatcher {
    fn drop(&mut self) {
        if let Some(watcher) = self.watcher.take() {
            drop(watcher);
        }
    }
}