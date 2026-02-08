use std::path::PathBuf;

use crate::kicad;

pub struct Cli {
    /// Override for the default config file path
    pub config: Option<PathBuf>,

    /// Override for the watch directory specified in the config file
    pub watch_dir: Option<PathBuf>,

    /// Override for the library name specified in the config file
    pub name: Option<String>,

    /// Library types to be activated
    pub libs: Vec<EcadArgs>,
}

#[derive(Debug, Clone)]
pub enum EcadArgs {
    KiCad(kicad::Args),
}

impl Cli {
    pub fn parse() -> anyhow::Result<Self> {
        let mut cli = Cli {
            config: None,
            watch_dir: None,
            name: None,
            libs: Vec::new(),
        };

        let mut args = std::env::args().skip(1).peekable();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--config" | "-c" => {
                    if let Some(config) = args.next() {
                        cli.config = Some(PathBuf::from(config));
                    } else {
                        eprintln!("Expected a value after --config");
                    }
                }
                "--watch-dir" | "-w" => {
                    if let Some(watch_dir) = args.next() {
                        cli.watch_dir = Some(PathBuf::from(watch_dir));
                    } else {
                        eprintln!("Expected a value after --watch-dir");
                    }
                }
                "--name" | "-n" => {
                    if let Some(name) = args.next() {
                        cli.name = Some(name);
                    } else {
                        eprintln!("Expected a value after --name");
                    }
                }
                "kicad" => {
                    let kicad_args = kicad::Args::parse(&mut args)?;
                    cli.libs.push(EcadArgs::KiCad(kicad_args));
                }
                _ => {
                    eprintln!("Unknown argument: {}", arg);
                }
            }
        }

        Ok(cli)
    }
}
