use notify::{Watcher, RecommendedWatcher, RecursiveMode, Event, EventKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc::{self, Receiver, Sender}};
use std::thread;
use std::time::Duration;
use crate::config::SyncConfig;
use crate::patterns::PatternMatcher;
use crate::sync::SyncEngine;
use crate::error::{SyncError, Result};

pub struct DirectoryWatcher {
    config: Arc<SyncConfig>,
    pattern_matcher: Arc<PatternMatcher>,
    sync_engine: Arc<Mutex<SyncEngine>>,
    watcher: Option<RecommendedWatcher>,
    event_receiver: Option<Receiver<notify::Result<Event>>>,
    is_running: Arc<Mutex<bool>>,
}

impl DirectoryWatcher {
    pub fn new(config: SyncConfig, pattern_matcher: PatternMatcher, sync_engine: SyncEngine) -> Self {
        Self {
            config: Arc::new(config),
            pattern_matcher: Arc::new(pattern_matcher),
            sync_engine: Arc::new(Mutex::new(sync_engine)),
            watcher: None,
            event_receiver: None,
            is_running: Arc::new(Mutex::new(false)),
        }
    }

    pub fn start(&mut self) -> Result<()> {
        let mut is_running = self.is_running.lock().unwrap();
        if *is_running {
            return Err(SyncError::WatcherError("Watcher is already running".to_string()));
        }

        let (tx, rx) = mpsc::channel();
        
        // Create watcher with proper error handling
        let mut watcher = notify::recommended_watcher(tx)
            .map_err(|e| SyncError::WatcherError(format!("Failed to create watcher: {}", e)))?;

        // Add watch paths with retry logic
        for path in &self.config.watch_paths {
            self.add_watch_path(&mut watcher, path)?;
        }

        self.watcher = Some(watcher);
        self.event_receiver = Some(rx);
        *is_running = true;

        // Start event processing thread
        let receiver = self.event_receiver.as_ref().unwrap();
        let config = Arc::clone(&self.config);
        let pattern_matcher = Arc::clone(&self.pattern_matcher);
        let sync_engine = Arc::clone(&self.sync_engine);
        let is_running_flag = Arc::clone(&self.is_running);

        thread::spawn(move || {
            Self::process_events(receiver, config, pattern_matcher, sync_engine, is_running_flag);
        });

        Ok(())
    }

    fn add_watch_path(&self, watcher: &mut RecommendedWatcher, path: &Path) -> Result<()> {
        let mut attempts = 0;
        const MAX_ATTEMPTS: u32 = 3;
        
        while attempts < MAX_ATTEMPTS {
            match watcher.watch(path, RecursiveMode::Recursive) {
                Ok(_) => {
                    println!("Successfully watching path: {}", path.display());
                    return Ok(());
                }
                Err(e) => {
                    attempts += 1;
                    if attempts >= MAX_ATTEMPTS {
                        return Err(SyncError::WatcherError(
                            format!("Failed to watch path {} after {} attempts: {}", 
                                   path.display(), MAX_ATTEMPTS, e)
                        ));
                    }
                    // Wait before retry to handle temporary filesystem issues
                    thread::sleep(Duration::from_millis(100 * attempts as u64));
                }
            }
        }
        
        unreachable!()
    }

    fn process_events(
        receiver: &Receiver<notify::Result<Event>>,
        config: Arc<SyncConfig>,
        pattern_matcher: Arc<PatternMatcher>,
        sync_engine: Arc<Mutex<SyncEngine>>,
        is_running: Arc<Mutex<bool>>,
    ) {
        while *is_running.lock().unwrap() {
            match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(Ok(event)) => {
                    if let Err(e) = Self::handle_event(event, &config, &pattern_matcher, &sync_engine) {
                        eprintln!("Error handling file system event: {}", e);
                    }
                }
                Ok(Err(e)) => {
                    eprintln!("File system watcher error: {}", e);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    // Normal timeout, continue loop
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    println!("Watcher event channel disconnected");
                    break;
                }
            }
        }
    }

    fn handle_event(
        event: Event,
        config: &SyncConfig,
        pattern_matcher: &PatternMatcher,
        sync_engine: &Arc<Mutex<SyncEngine>>,
    ) -> Result<()> {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_) => {
                for path in event.paths {
                    if !pattern_matcher.should_sync(&path) {
                        continue;
                    }

                    // Add debouncing to prevent rapid successive sync operations
                    thread::sleep(Duration::from_millis(config.debounce_delay_ms));
                    
                    let mut engine = sync_engine.lock().unwrap();
                    engine.sync_file(&path)?;
                }
            }
            _ => {
                // Ignore other event types for now
            }
        }
        Ok(())
    }

    pub fn stop(&mut self) -> Result<()> {
        let mut is_running = self.is_running.lock().unwrap();
        if !*is_running {
            return Ok(()); // Already stopped
        }

        *is_running = false;
        
        // Drop the watcher to stop watching
        if let Some(watcher) = self.watcher.take() {
            drop(watcher);
        }
        
        // Clear the receiver
        self.event_receiver = None;
        
        println!("Directory watcher stopped");
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        *self.is_running.lock().unwrap()
    }
}

impl Drop for DirectoryWatcher {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}