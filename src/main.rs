// SPDX-FileCopyrightText: 2024-2026 Ohin "Kazani" Taylor <kazani@kazani.dev>
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::{path::PathBuf, str::FromStr};

use clap::Parser;
use impertio::{config::Config, files::FileDispatcher};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(help = "The source directory.")]
    source: String,
    #[arg(short, long, default_value = ".", help = "The destination directory")]
    dest: String,
}

fn main() -> anyhow::Result<()> {
    let log_environ = env_logger::Env::new()
        .filter("IMPERTIO_LOG")
        .write_style("IMPERTIO_LOG_STYLE");
    let mut log_builder = env_logger::Builder::new();

    log_builder.filter_level(log::LevelFilter::Info);
    log_builder.parse_env(log_environ);
    log_builder.init();

    let args = Args::parse();

    let mut config_path = PathBuf::from_str(&args.source)?;
    config_path.push("impertio.yaml");

    let config = if config_path.exists() {
        serde_yaml::from_str(&std::fs::read_to_string(config_path)?)?
    } else {
        Config::default()
    };

    log::info!("Beginning to process `{}`", args.source);
    log::info!("Outputting to `{}`", args.dest);

    if !std::fs::exists(&args.dest).unwrap_or(false) {
        std::fs::create_dir(&args.dest).unwrap();

        log::info!(
            "Created output directory at `{}`",
            PathBuf::from(&args.dest)
                .canonicalize()
                .unwrap()
                .to_str()
                .unwrap()
        );
    }

    let mut fd = FileDispatcher::new(&args.source, config);

    fd.handle_files(args.dest, args.source)?;

    log::info!("Done.");

    Ok(())
}
