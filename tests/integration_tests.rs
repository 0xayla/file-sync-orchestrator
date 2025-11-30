use file_sync_orchestrator::*;
use std::fs;
use std::path::Path;
use tempfile::TempDir;
use tokio::time::{sleep, Duration};

#[tokio::test]
async fn test_basic_sync_workflow() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("source");
    let target_dir = temp_dir.path().join("target");
    
    fs::create_dir_all(&source_dir).unwrap();
    fs::create_dir_all(&target_dir).unwrap();
    
    let config = config::SyncConfig {
        source_path: source_dir.clone(),
        target_path: target_dir.clone(),
        patterns: vec!["*.txt".to_string()],
        conflict_strategy: conflict::ConflictStrategy::KeepNewer,
        watch_enabled: false,
        compression_enabled: false,
        history_enabled: true,
        backup_enabled: true,
    };
    
    // Create test file
    let test_file = source_dir.join("test.txt");
    fs::write(&test_file, "Hello, World!").unwrap();
    
    // Perform sync
    let mut orchestrator = sync::SyncOrchestrator::new(config).unwrap();
    let result = orchestrator.sync().await;
    assert!(result.is_ok());
    
    // Verify file was synced
    let target_file = target_dir.join("test.txt");
    assert!(target_file.exists());
    assert_eq!(fs::read_to_string(&target_file).unwrap(), "Hello, World!");
}

#[tokio::test]
async fn test_pattern_filtering() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("source");
    let target_dir = temp_dir.path().join("target");
    
    fs::create_dir_all(&source_dir).unwrap();
    fs::create_dir_all(&target_dir).unwrap();
    
    let config = config::SyncConfig {
        source_path: source_dir.clone(),
        target_path: target_dir.clone(),
        patterns: vec!["*.txt".to_string()],
        conflict_strategy: conflict::ConflictStrategy::KeepNewer,
        watch_enabled: false,
        compression_enabled: false,
        history_enabled: false,
        backup_enabled: false,
    };
    
    // Create files with different extensions
    fs::write(source_dir.join("included.txt"), "include me").unwrap();
    fs::write(source_dir.join("excluded.log"), "exclude me").unwrap();
    
    let mut orchestrator = sync::SyncOrchestrator::new(config).unwrap();
    orchestrator.sync().await.unwrap();
    
    // Verify only .txt file was synced
    assert!(target_dir.join("included.txt").exists());
    assert!(!target_dir.join("excluded.log").exists());
}

#[tokio::test]
async fn test_conflict_resolution() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("source");
    let target_dir = temp_dir.path().join("target");
    
    fs::create_dir_all(&source_dir).unwrap();
    fs::create_dir_all(&target_dir).unwrap();
    
    let config = config::SyncConfig {
        source_path: source_dir.clone(),
        target_path: target_dir.clone(),
        patterns: vec!["*".to_string()],
        conflict_strategy: conflict::ConflictStrategy::KeepNewer,
        watch_enabled: false,
        compression_enabled: false,
        history_enabled: true,
        backup_enabled: true,
    };
    
    let test_file = "conflict.txt";
    let source_file = source_dir.join(test_file);
    let target_file = target_dir.join(test_file);
    
    // Create older file in target
    fs::write(&target_file, "older content").unwrap();
    sleep(Duration::from_millis(10)).await;
    
    // Create newer file in source
    fs::write(&source_file, "newer content").unwrap();
    
    let mut orchestrator = sync::SyncOrchestrator::new(config).unwrap();
    orchestrator.sync().await.unwrap();
    
    // Verify newer content was kept
    assert_eq!(fs::read_to_string(&target_file).unwrap(), "newer content");
}

#[tokio::test]
async fn test_recovery_operations() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("source");
    let target_dir = temp_dir.path().join("target");
    
    fs::create_dir_all(&source_dir).unwrap();
    fs::create_dir_all(&target_dir).unwrap();
    
    let config = config::SyncConfig {
        source_path: source_dir.clone(),
        target_path: target_dir.clone(),
        patterns: vec!["*".to_string()],
        conflict_strategy: conflict::ConflictStrategy::KeepNewer,
        watch_enabled: false,
        compression_enabled: false,
        history_enabled: true,
        backup_enabled: true,
    };
    
    // Initial sync
    fs::write(source_dir.join("test.txt"), "original").unwrap();
    let mut orchestrator = sync::SyncOrchestrator::new(config).unwrap();
    orchestrator.sync().await.unwrap();
    
    // Modify file
    fs::write(source_dir.join("test.txt"), "modified").unwrap();
    orchestrator.sync().await.unwrap();
    
    // Test recovery
    let recovery_manager = recovery::RecoveryManager::new(&orchestrator.config);
    let snapshots = recovery_manager.list_snapshots().unwrap();
    assert!(!snapshots.is_empty());
    
    // Restore from backup
    recovery_manager.restore_from_snapshot(&snapshots[0]).unwrap();
    assert_eq!(fs::read_to_string(target_dir.join("test.txt")).unwrap(), "original");
}