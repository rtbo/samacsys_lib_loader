use std::{path::PathBuf, process::ExitCode};

use notify::EventKind;

use crate::{
    cli::EcadArgs,
    config::Config,
    samac::{Archive, SamacError},
};

mod cli;
mod config;
mod kicad;
mod logger;
mod samac;
mod watch;

use cli::Cli;
pub use logger::color;

#[tokio::main]
async fn main() -> ExitCode {
    logger::init_with_level(log::Level::Info).expect("Failed to initialize logger");

    match run().await {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            log::error!("{:?}", color::red(&e));
            ExitCode::FAILURE
        }
    }
}

async fn run() -> anyhow::Result<()> {
    let cli = Cli::parse()?;

    let config = read_config(cli).await?;

    if !config.watch_dir.is_dir() {
        return Err(anyhow::anyhow!(
            "Watch directory {:?} does not exist or is not a directory",
            config.watch_dir
        ));
    }

    log::info!(
        "Watching download directory: {}",
        color::blue(&config.watch_dir.display())
    );

    if config.kicad.is_none() {
        log::warn!("No configuration found for KiCad library. Exiting");
        return Ok(());
    } else {
        config.kicad.as_ref().unwrap().describe(&config.name);
    }

    let (tx, mut rx) = tokio::sync::mpsc::channel(100);
    let watch_task = tokio::spawn(async move {
        if let Err(e) = watch::watch_dir(&config.watch_dir, tx).await {
            log::error!("Failed to watch directory: {:?}", e);
        }
    });

    while let Some(event) = rx.recv().await {
        let Ok(event) = event else {
            log::error!("Failed to receive watch event: {:?}", event);
            continue;
        };
        if is_processable_event(&event.kind) && !event.paths.is_empty() {
            let samac_file = Archive::read_from_file(&event.paths[0]).await;
            let filename = event.paths[0]
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            match samac_file {
                Ok(archive) => {
                    log::info!("Processing SamacSys archive: {}", color::green(&filename));
                    if let Some(kicad) = &config.kicad {
                        if let Err(e) = kicad::handle_archive(archive, &config.name, kicad).await {
                            log::error!("Failed to handle archive {:?}: {:?}", event.paths[0], e);
                        }
                        log::info!("");
                    }
                }
                Err(SamacError::NotSamacFile) => {
                    log::debug!(
                        "File {:?} is not a SamacSys archive, ignoring",
                        color::blue(&event.paths[0])
                    );
                }
                Err(e) => log::error!("Failed to process file {:?}: {:?}", event.paths[0], e),
            }
        } else {
            log::debug!("Ignoring event: {:?}", event);
        }
    }

    log::info!("Shutting down...");
    watch_task.await?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn is_processable_event(kind: &EventKind) -> bool {
    use notify::event::ModifyKind;
    matches!(kind, EventKind::Modify(ModifyKind::Any))
}

#[cfg(not(target_os = "windows"))]
fn is_processable_event(kind: &EventKind) -> bool {
    use notify::event::{AccessKind, AccessMode};
    matches!(
        kind,
        EventKind::Access(AccessKind::Close(AccessMode::Write))
    )
}

async fn read_config(cli: Cli) -> anyhow::Result<Config> {
    let config_path = match cli.config {
        Some(path) => path,
        None => default_config_path().await?,
    };

    let mut config = if config_path.exists() {
        log::info!("Using config file at {:?}", config_path);
        Config::read_from_file(&config_path).await?
    } else {
        log::info!(
            "No config file found at {:?}, using default configuration",
            config_path
        );
        Config::default()
    };

    if let Some(watch_dir) = cli.watch_dir {
        log::info!(
            "Overriding watch directory with CLI argument: {:?}",
            watch_dir
        );
        config.watch_dir = watch_dir;
    }
    if let Some(name) = cli.name {
        log::info!("Overriding library name with CLI argument: {}", name);
        config.name = name;
    }

    for lib in cli.libs {
        match lib {
            EcadArgs::KiCad(kicad_args) => {
                // default <- toml <- cli
                let mut kicad_config = kicad::default_config().await;
                if let Some(toml_config) = &config.kicad {
                    kicad_config.merge(toml_config.clone());
                }
                kicad_config.merge_args(kicad_args);
                config.kicad = Some(kicad_config);
            }
        }
    }

    Ok(config)
}

async fn default_config_path() -> anyhow::Result<PathBuf> {
    let mut config_path = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;
    config_path.push("samacsys_lib_loader");
    config_path.push("config.toml");
    Ok(config_path)
}
