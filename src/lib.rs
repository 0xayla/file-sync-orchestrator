//! File Sync Orchestrator
//! 
//! An automated file synchronization tool with conflict resolution and selective sync patterns.
//! 
//! # Features
//! 
//! - Pattern-based file filtering
//! - Conflict detection and resolution strategies  
//! - Real-time directory watching and sync triggers

pub mod config;
pub mod conflict;
pub mod error;
pub mod patterns;
pub mod sync;
pub mod watcher;

pub use error::{Result, SyncError};
