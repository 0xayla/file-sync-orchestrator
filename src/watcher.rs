use std::sync::{Arc, Mutex};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::collections::{HashMap, VecDeque};
use notify::{Watcher, RecursiveMode, Event, EventKind, recommended_watcher};
use tokio::sync::mpsc;
use crate::error::SyncError;
use crate::patterns::PatternMatcher;
use crate::config::SyncConfig;

#[derive(Debug, Clone)]
pub struct FileEvent {
    pub path: PathBuf,
    pub kind: FileEventKind,
    pub timestamp: Instant,
}

#[derive(Debug, Clone)]
pub enum FileEventKind {
    Created,
    Modified,
    Deleted,
    Renamed { from: PathBuf, to: PathBuf },
}

struct EventBuffer {
    events: VecDeque<FileEvent>,
    last_flush: Instant,
    debounce_duration: Duration,
}

impl EventBuffer {
    fn new(debounce_duration: Duration) -> Self {
        Self {
            events: VecDeque::new(),
            last_flush: Instant::now(),
            debounce_duration,
        }
    }

    fn add_event(&mut self, event: FileEvent) {
        // Remove duplicate events for the same path
        self.events.retain(|e| e.path != event.path);
        self.events.push_back(event);
    }

    fn should_flush(&self) -> bool {
        !self.events.is_empty() && 
        self.last_flush.elapsed() >= self.debounce_duration
    }

    fn flush(&mut self) -> Vec<FileEvent> {
        let events = self.events.drain(..).collect();
        self.last_flush = Instant::now();
        events
    }
}

pub struct DirectoryWatcher {
    config: Arc<SyncConfig>,
    pattern_matcher: Arc<PatternMatcher>,
    event_buffer: Arc<Mutex<EventBuffer>>,
    watcher: Option<Box<dyn Watcher + Send>>,
}

impl DirectoryWatcher {
    pub fn new(config: SyncConfig, pattern_matcher: PatternMatcher) -> Self {
        let debounce_duration = Duration::from_millis(config.debounce_ms.unwrap_or(500));
        
        Self {
            config: Arc::new(config),
            pattern_matcher: Arc::new(pattern_matcher),
            event_buffer: Arc::new(Mutex::new(EventBuffer::new(debounce_duration))),
            watcher: None,
        }
    }

    pub async fn start_watching(&mut self) -> Result<mpsc::Receiver<Vec<FileEvent>>, SyncError> {
        let (tx, rx) = mpsc::channel(1000);
        let event_buffer = Arc::clone(&self.event_buffer);
        let pattern_matcher = Arc::clone(&self.pattern_matcher);
        let config = Arc::clone(&self.config);

        let (notify_tx, mut notify_rx) = mpsc::channel(1000);

        // Create watcher with proper error handling
        let mut watcher = recommended_watcher(move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                let _ = notify_tx.try_send(event);
            }
        })
        .map_err(|e| SyncError::WatcherError(format!("Failed to create watcher: {}", e)))?;

        // Watch source directory
        watcher.watch(&self.config.source_dir, RecursiveMode::Recursive)
            .map_err(|e| SyncError::WatcherError(format!("Failed to watch directory: {}", e)))?;

        self.watcher = Some(Box::new(watcher));

        // Spawn event processing task
        let event_buffer_clone = Arc::clone(&event_buffer);
        let pattern_matcher_clone = Arc::clone(&pattern_matcher);
        tokio::spawn(async move {
            while let Some(event) = notify_rx.recv().await {
                if let Some(file_event) = Self::convert_notify_event(event, &pattern_matcher_clone) {
                    if let Ok(mut buffer) = event_buffer_clone.lock() {
                        buffer.add_event(file_event);
                    }
                }
            }
        });

        // Spawn debouncing task
        let event_buffer_debounce = Arc::clone(&event_buffer);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(100));
            
            loop {
                interval.tick().await;
                
                if let Ok(mut buffer) = event_buffer_debounce.lock() {
                    if buffer.should_flush() {
                        let events = buffer.flush();
                        if !events.is_empty() {
                            let _ = tx.send(events).await;
                        }
                    }
                }
            }
        });

        Ok(rx)
    }

    fn convert_notify_event(
        event: Event, 
        pattern_matcher: &PatternMatcher
    ) -> Option<FileEvent> {
        let path = event.paths.first()?.clone();
        
        // Filter out files that don't match patterns
        if !pattern_matcher.should_include(&path) {
            return None;
        }

        let timestamp = Instant::now();
        let kind = match event.kind {
            EventKind::Create(_) => FileEventKind::Created,
            EventKind::Modify(_) => FileEventKind::Modified,
            EventKind::Remove(_) => FileEventKind::Deleted,
            _ => return None,
        };

        Some(FileEvent {
            path,
            kind,
            timestamp,
        })
    }

    pub async fn stop_watching(&mut self) {
        if let Some(mut watcher) = self.watcher.take() {
            // Watcher will be dropped here, stopping the watching
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_event_buffer_debouncing() {
        let mut buffer = EventBuffer::new(Duration::from_millis(100));
        let path = PathBuf::from("test.txt");
        
        buffer.add_event(FileEvent {
            path: path.clone(),
            kind: FileEventKind::Created,
            timestamp: Instant::now(),
        });
        
        assert!(!buffer.should_flush());
        
        // Wait for debounce period
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert!(buffer.should_flush());
        
        let events = buffer.flush();
        assert_eq!(events.len(), 1);
    }
}