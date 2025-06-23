//! Progress tracking and reporting for file sync operations

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::error::SyncResult;

/// Progress information for a sync operation
#[derive(Debug, Clone, Default)]
pub struct ProgressInfo {
    pub total_files: usize,
    pub processed_files: usize,
    pub total_bytes: u64,
    pub processed_bytes: u64,
    pub current_file: Option<String>,
    pub start_time: Option<Instant>,
    pub errors: usize,
    pub conflicts: usize,
}

impl ProgressInfo {
    pub fn new(total_files: usize, total_bytes: u64) -> Self {
        Self {
            total_files,
            total_bytes,
            start_time: Some(Instant::now()),
            ..Default::default()
        }
    }

    pub fn progress_percentage(&self) -> f32 {
        if self.total_files == 0 {
            return 0.0;
        }
        (self.processed_files as f32 / self.total_files as f32) * 100.0
    }

    pub fn bytes_percentage(&self) -> f32 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        (self.processed_bytes as f32 / self.total_bytes as f32) * 100.0
    }

    pub fn elapsed_time(&self) -> Option<Duration> {
        self.start_time.map(|start| start.elapsed())
    }

    pub fn estimated_remaining(&self) -> Option<Duration> {
        if let Some(elapsed) = self.elapsed_time() {
            if self.processed_files > 0 && self.processed_files < self.total_files {
                let rate = elapsed.as_secs_f64() / self.processed_files as f64;
                let remaining_files = self.total_files - self.processed_files;
                return Some(Duration::from_secs_f64(rate * remaining_files as f64));
            }
        }
        None
    }
}

/// Progress reporter trait for different output formats
pub trait ProgressReporter: Send + Sync {
    fn report(&self, progress: &ProgressInfo);
    fn finish(&self, progress: &ProgressInfo);
    fn error(&self, message: &str);
}

/// Console progress reporter
pub struct ConsoleReporter {
    verbose: bool,
}

impl ConsoleReporter {
    pub fn new(verbose: bool) -> Self {
        Self { verbose }
    }
}

impl ProgressReporter for ConsoleReporter {
    fn report(&self, progress: &ProgressInfo) {
        if self.verbose {
            if let Some(file) = &progress.current_file {
                println!("Processing: {}", file);
            }
        }
        
        let percentage = progress.progress_percentage();
        let bytes_pct = progress.bytes_percentage();
        
        print!("\rProgress: {:.1}% ({}/{}) | Data: {:.1}% ({}/{})", 
               percentage, progress.processed_files, progress.total_files,
               bytes_pct, format_bytes(progress.processed_bytes), 
               format_bytes(progress.total_bytes));
        
        if let Some(remaining) = progress.estimated_remaining() {
            print!(" | ETA: {}", format_duration(remaining));
        }
        
        if progress.errors > 0 || progress.conflicts > 0 {
            print!(" | Errors: {} Conflicts: {}", progress.errors, progress.conflicts);
        }
    }

    fn finish(&self, progress: &ProgressInfo) {
        println!("\nSync completed!");
        println!("Files processed: {}", progress.processed_files);
        println!("Bytes transferred: {}", format_bytes(progress.processed_bytes));
        
        if let Some(elapsed) = progress.elapsed_time() {
            println!("Time taken: {}", format_duration(elapsed));
        }
        
        if progress.errors > 0 {
            println!("Errors encountered: {}", progress.errors);
        }
        
        if progress.conflicts > 0 {
            println!("Conflicts resolved: {}", progress.conflicts);
        }
    }

    fn error(&self, message: &str) {
        eprintln!("Error: {}", message);
    }
}

/// Progress tracker that manages progress state and reporters
pub struct ProgressTracker {
    progress: Arc<Mutex<ProgressInfo>>,
    reporters: Vec<Box<dyn ProgressReporter>>,
}

impl ProgressTracker {
    pub fn new(total_files: usize, total_bytes: u64) -> Self {
        Self {
            progress: Arc::new(Mutex::new(ProgressInfo::new(total_files, total_bytes))),
            reporters: Vec::new(),
        }
    }

    pub fn add_reporter(&mut self, reporter: Box<dyn ProgressReporter>) {
        self.reporters.push(reporter);
    }

    pub fn update_current_file(&self, file: String) {
        if let Ok(mut progress) = self.progress.lock() {
            progress.current_file = Some(file);
        }
        self.report();
    }

    pub fn increment_processed(&self, bytes: u64) {
        if let Ok(mut progress) = self.progress.lock() {
            progress.processed_files += 1;
            progress.processed_bytes += bytes;
        }
        self.report();
    }

    pub fn increment_errors(&self) {
        if let Ok(mut progress) = self.progress.lock() {
            progress.errors += 1;
        }
        self.report();
    }

    pub fn increment_conflicts(&self) {
        if let Ok(mut progress) = self.progress.lock() {
            progress.conflicts += 1;
        }
        self.report();
    }

    pub fn finish(&self) {
        if let Ok(progress) = self.progress.lock() {
            for reporter in &self.reporters {
                reporter.finish(&progress);
            }
        }
    }

    pub fn error(&self, message: &str) {
        for reporter in &self.reporters {
            reporter.error(message);
        }
    }

    pub fn get_progress(&self) -> SyncResult<ProgressInfo> {
        self.progress.lock()
            .map(|p| p.clone())
            .map_err(|_| crate::error::SyncError::Other("Failed to acquire progress lock".to_string()))
    }

    fn report(&self) {
        if let Ok(progress) = self.progress.lock() {
            for reporter in &self.reporters {
                reporter.report(&progress);
            }
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{} {}", bytes, UNITS[unit_index])
    } else {
        format!("{:.2} {}", size, UNITS[unit_index])
    }
}

fn format_duration(duration: Duration) -> String {
    let total_seconds = duration.as_secs();
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progress_percentage() {
        let mut progress = ProgressInfo::new(100, 1000);
        assert_eq!(progress.progress_percentage(), 0.0);
        
        progress.processed_files = 50;
        assert_eq!(progress.progress_percentage(), 50.0);
        
        progress.processed_files = 100;
        assert_eq!(progress.progress_percentage(), 100.0);
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1536), "1.50 KB");
        assert_eq!(format_bytes(1048576), "1.00 MB");
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(Duration::from_secs(30)), "30s");
        assert_eq!(format_duration(Duration::from_secs(90)), "1m 30s");
        assert_eq!(format_duration(Duration::from_secs(3661)), "1h 1m 1s");
    }
}