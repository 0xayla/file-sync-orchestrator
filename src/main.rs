use clap::{Arg, Command};
use env_logger::Env;
use log::{error, info, warn};
use std::path::PathBuf;
use std::process;

use file_sync_orchestrator::config::{Config, ConfigError};
use file_sync_orchestrator::error::SyncError;
use file_sync_orchestrator::sync::SyncEngine;

fn main() {
    // Initialize logger from environment or default to info
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let matches = Command::new("file-sync-orchestrator")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Automated file synchronization tool with conflict resolution")
        .arg(
            Arg::new("config")
                .short('c')
                .long("config")
                .value_name("FILE")
                .help("Configuration file path")
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("source")
                .short('s')
                .long("source")
                .value_name("DIR")
                .help("Source directory")
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("destination")
                .short('d')
                .long("destination")
                .value_name("DIR")
                .help("Destination directory")
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("dry-run")
                .long("dry-run")
                .help("Perform a dry run without making changes")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("once")
                .long("once")
                .help("Sync once and exit (disable watching)")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .help("Enable verbose logging")
                .action(clap::ArgAction::Count),
        )
        .get_matches();

    // Load configuration
    let mut config = match matches.get_one::<PathBuf>("config") {
        Some(config_path) => {
            match Config::load_from_file(config_path) {
                Ok(config) => {
                    info!("Loaded configuration from: {}", config_path.display());
                    config
                }
                Err(ConfigError::FileNotFound(_)) => {
                    warn!("Configuration file not found, using defaults");
                    Config::default()
                }
                Err(e) => {
                    error!("Failed to load configuration: {}", e);
                    process::exit(1);
                }
            }
        }
        None => {
            info!("Using default configuration with environment overrides");
            Config::load_from_env()
        }
    };

    // Apply command line overrides
    if let Some(source) = matches.get_one::<PathBuf>("source") {
        config.sync.source = source.clone();
    }
    if let Some(destination) = matches.get_one::<PathBuf>("destination") {
        config.sync.destination = destination.clone();
    }
    if matches.get_flag("dry-run") {
        config.sync.dry_run = true;
        info!("Dry run mode enabled - no changes will be made");
    }
    if matches.get_flag("once") {
        config.sync.watch_enabled = false;
        info!("One-time sync mode enabled");
    }

    // Adjust log level based on verbosity
    match matches.get_count("verbose") {
        0 => {}, // Use config default
        1 => config.logging.level = "debug".to_string(),
        _ => config.logging.level = "trace".to_string(),
    }

    // Validate final configuration
    if let Err(e) = config.validate() {
        error!("Configuration validation failed: {}", e);
        process::exit(1);
    }

    info!("Starting file sync orchestrator");
    info!("Source: {}", config.sync.source.display());
    info!("Destination: {}", config.sync.destination.display());
    info!("Watch enabled: {}", config.sync.watch_enabled);
    info!("Conflict resolution: {:?}", config.sync.conflict_resolution);

    // Initialize and run sync engine
    match run_sync(config) {
        Ok(_) => {
            info!("File sync completed successfully");
        }
        Err(e) => {
            error!("Sync failed: {}", e);
            process::exit(1);
        }
    }
}

fn run_sync(config: Config) -> Result<(), SyncError> {
    let mut engine = SyncEngine::new(config)?;
    
    if engine.config().sync.watch_enabled {
        info!("Starting continuous sync with file watching");
        engine.run_continuous()?;
    } else {
        info!("Performing one-time sync");
        engine.sync_once()?;
    }
    
    Ok(())
}