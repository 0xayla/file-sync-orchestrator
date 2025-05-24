use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use std::collections::HashMap;
use notify::{Watcher, RecommendedWatcher, Config, Event, EventKind, RecursiveMode};
use crate::error::SyncError;

#[derive(Debug, Clone)]
pub struct WatchEvent {
    pub path: PathBuf,
    pub kind: WatchEventKind,
    pub timestamp: Instant,
}

#[derive(Debug, Clone, PartialEq)]
pub enum WatchEventKind {
    Created,
    Modified,
    Deleted,
    Moved { from: PathBuf },
}

pub struct DirectoryWatcher {
    watcher: RecommendedWatcher,
    event_tx: Sender<WatchEvent>,
    debounce_map: Arc<Mutex<HashMap<PathBuf, Instant>>>,
    debounce_duration: Duration,
}

impl DirectoryWatcher {
    pub fn new(debounce_ms: u64) -> Result<(Self, Receiver<WatchEvent>), SyncError> {
        let (event_tx, event_rx) = channel();
        let debounce_map = Arc::new(Mutex::new(HashMap::new()));
        let debounce_duration = Duration::from_millis(debounce_ms);
        
        let event_tx_clone = event_tx.clone();
        let debounce_map_clone = debounce_map.clone();
        
        let watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                Self::handle_raw_event(event, &event_tx_clone, &debounce_map_clone, debounce_duration);
            }
        }).map_err(|e| SyncError::WatcherInit(e.to_string()))?;
        
        Ok((DirectoryWatcher {
            watcher,
            event_tx,
            debounce_map,
            debounce_duration,
        }, event_rx))
    }
    
    fn handle_raw_event(
        event: Event,
        tx: &Sender<WatchEvent>,
        debounce_map: &Arc<Mutex<HashMap<PathBuf, Instant>>>,
        debounce_duration: Duration,
    ) {
        for path in event.paths {
            // Apply debouncing to prevent duplicate events
            let now = Instant::now();
            {
                let mut map = debounce_map.lock().unwrap();
                if let Some(last_time) = map.get(&path) {
                    if now.duration_since(*last_time) < debounce_duration {
                        continue; // Skip this event due to debouncing
                    }
                }
                map.insert(path.clone(), now);
            }
            
            let watch_event = match event.kind {
                EventKind::Create(_) => WatchEvent {
                    path: path.clone(),
                    kind: WatchEventKind::Created,
                    timestamp: now,
                },
                EventKind::Modify(_) => WatchEvent {
                    path: path.clone(),
                    kind: WatchEventKind::Modified,
                    timestamp: now,
                },
                EventKind::Remove(_) => WatchEvent {
                    path: path.clone(),
                    kind: WatchEventKind::Deleted,
                    timestamp: now,
                },
                EventKind::Other => continue, // Ignore other event types
                _ => continue,
            };
            
            // Send event in a separate thread to avoid blocking the watcher
            let tx_clone = tx.clone();
            std::thread::spawn(move || {
                if let Err(_) = tx_clone.send(watch_event) {
                    // Receiver has been dropped, silently ignore
                }
            });
        }
    }
    
    pub fn watch<P: AsRef<Path>>(&mut self, path: P) -> Result<(), SyncError> {
        self.watcher.watch(path.as_ref(), RecursiveMode::Recursive)
            .map_err(|e| SyncError::WatcherError(format!("Failed to watch path: {}", e)))
    }
    
    pub fn unwatch<P: AsRef<Path>>(&mut self, path: P) -> Result<(), SyncError> {
        self.watcher.unwatch(path.as_ref())
            .map_err(|e| SyncError::WatcherError(format!("Failed to unwatch path: {}", e)))
    }
    
    pub fn cleanup_debounce_map(&self) {
        let cutoff = Instant::now() - (self.debounce_duration * 10);
        let mut map = self.debounce_map.lock().unwrap();
        map.retain(|_, timestamp| *timestamp > cutoff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;
    
    #[test]
    fn test_watcher_creation() {
        let result = DirectoryWatcher::new(100);
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_watch_directory() {
        let temp_dir = TempDir::new().unwrap();
        let (mut watcher, _rx) = DirectoryWatcher::new(100).unwrap();
        
        let result = watcher.watch(temp_dir.path());
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_debounce_cleanup() {
        let (watcher, _rx) = DirectoryWatcher::new(100).unwrap();
        watcher.cleanup_debounce_map();
        // Should not panic
    }
}