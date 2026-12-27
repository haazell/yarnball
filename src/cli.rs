use std::path::PathBuf;
use clap::{ValueHint, Parser, Subcommand, Args, ValueEnum};

/// An incremental game about endless yarn and not enough cats.
#[derive(Debug, Clone, Parser)]
#[command(version)]
pub(crate) struct Cli {
    /// Directory for settings.
    /// 
    /// Defaults to the platform's standard config directory.
    #[arg(
        long,
        global = true,
        value_name = "DIR",
        value_hint = ValueHint::DirPath,
        env = "YARNBALL_CONFIG_DIR",
    )]
    pub config_dir: Option<PathBuf>,

    /// Directory for game data.
    /// 
    /// Defaults to the platform's standard data directory.
    #[arg(
        long,
        global = true,
        value_name = "DIR",
        value_hint = ValueHint::DirPath,
        env = "YARNBALL_DATA_DIR",
    )]
    pub data_dir: Option<PathBuf>,

    /// Directory for state.
    /// 
    /// Defaults to the platform's state directory (the local data directory on
    /// Windows and macOS).
    #[arg(
        long,
        global = true,
        value_name = "DIR",
        value_hint = ValueHint::DirPath,
        env = "YARNBALL_STATE_DIR",
    )]
    pub state_dir: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Subcommand)]
pub(crate) enum Command {
    Dir(Dir),
}

/// Print the directories the game uses.
#[derive(Debug, Clone, Args)]
pub(crate) struct Dir {
    /// Which directory to print; prints all if omitted.
    pub which: Option<DirKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum DirKind {
    /// Settings.
    Config,

    /// Game data.
    Data,

    /// State.
    State,
}
