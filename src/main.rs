//! An incremental game about endless yarn and not enough cats.

mod decimal;
mod fs;
mod cli;
mod paths;
mod commands;
mod game;

use self::{cli::Cli, paths::Paths};
use miette::{Result, miette};
use clap::Parser as _;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let paths = Paths::new(cli.config_dir, cli.data_dir, cli.state_dir)
        .ok_or_else(|| miette!(
            help = "pass --config-dir, --data-dir and --state-dir",
            "could not find your home directory",
        ))?;
    
    for dir in paths.dirs() {
        fs::dir::create_all(dir)?;
    }

    commands::run(&cli.command, &paths)
}
