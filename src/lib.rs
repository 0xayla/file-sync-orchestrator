pub mod config;
pub mod conflict;
pub mod error;
pub mod file_ops;
pub mod metadata;
pub mod patterns;
pub mod sync;
pub mod watcher;

pub use config::Config;
pub use error::SyncError;
pub use metadata::{FileMetadata, FileChange, ChangeType};
pub use patterns::PatternMatcher;
pub use sync::SyncEngine;
pub use watcher::DirectoryWatcher;