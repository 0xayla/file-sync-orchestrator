use notify::{RecommendedWatcher, RecursiveMode, Watcher, Config};
use std::sync::mpsc;
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum WatchEvent {
    Created(String),
    Modified(String),
    Deleted(String),
    Renamed { from: String, to: String },
}

#[derive(Debug)]
pub enum WatcherError {
    Setup(String),
    Watch(String),
    Channel(String),
}

impl std::fmt::Display for WatcherError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WatcherError::Setup(msg) => write!(f, "Watcher setup error: {}", msg),
            WatcherError::Watch(msg) => write!(f, "Watch error: {}", msg),
            WatcherError::Channel(msg) => write!(f, "Channel error: {}", msg),
        }
    }
}

impl std::error::Error for WatcherError {}

pub struct DirectoryWatcher {
    watcher: RecommendedWatcher,
    receiver: mpsc::Receiver<WatchEvent>,
}

impl DirectoryWatcher {
    pub fn new() -> Result<Self, WatcherError> {
        let (tx, receiver) = mpsc::channel();
        
        let watcher = notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
            match res {
                Ok(event) => {
                    let watch_event = match event.kind {
                        notify::EventKind::Create(_) => {
                            if let Some(path) = event.paths.first() {
                                WatchEvent::Created(path.to_string_lossy().to_string())
                            } else {
                                return;
                            }
                        }
                        notify::EventKind::Modify(_) => {
                            if let Some(path) = event.paths.first() {
                                WatchEvent::Modified(path.to_string_lossy().to_string())
                            } else {
                                return;
                            }
                        }
                        notify::EventKind::Remove(_) => {
                            if let Some(path) = event.paths.first() {
                                WatchEvent::Deleted(path.to_string_lossy().to_string())
                            } else {
                                return;
                            }
                        }
                        _ => return,
                    };
                    
                    if let Err(_) = tx.send(watch_event) {
                        eprintln!("Failed to send watch event");
                    }
                }
                Err(e) => eprintln!("Watch error: {:?}", e),
            }
        }).map_err(|e| WatcherError::Setup(e.to_string()))?;
        
        Ok(DirectoryWatcher {
            watcher,
            receiver,
        })
    }
    
    pub fn watch_path<P: AsRef<Path>>(&mut self, path: P) -> Result<(), WatcherError> {
        self.watcher
            .watch(path.as_ref(), RecursiveMode::Recursive)
            .map_err(|e| WatcherError::Watch(e.to_string()))
    }
    
    pub fn unwatch_path<P: AsRef<Path>>(&mut self, path: P) -> Result<(), WatcherError> {
        self.watcher
            .unwatch(path.as_ref())
            .map_err(|e| WatcherError::Watch(e.to_string()))
    }
    
    pub fn recv_event(&self) -> Result<WatchEvent, WatcherError> {
        self.receiver
            .recv()
            .map_err(|e| WatcherError::Channel(e.to_string()))
    }
    
    pub fn try_recv_event(&self) -> Option<WatchEvent> {
        self.receiver.try_recv().ok()
    }
    
    pub fn recv_timeout(&self, timeout: Duration) -> Result<WatchEvent, WatcherError> {
        self.receiver
            .recv_timeout(timeout)
            .map_err(|e| WatcherError::Channel(e.to_string()))
    }
}