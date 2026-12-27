use crate::{cli::{Command, Dir, DirKind}, paths::Paths};
use std::io::{self, Write as _};
use miette::{Result, IntoDiagnostic as _};

/// Dispatches `command` to its handler.
pub(crate) fn run(command: &Command, paths: &Paths) -> Result<()> {
    match command {
        Command::Dir(command) => dir(command, paths),
    }
}

fn dir(command: &Dir, paths: &Paths) -> Result<()> {
    let mut out = io::stdout().lock();

    let Some(which) = command.which else {
        for (label, path) in [
            ("config", paths.config_dir()),
            ("data", paths.data_dir()),
            ("state", paths.state_dir()),
        ] {
            writeln!(out, "{label}: {}", path.display()).into_diagnostic()?;
        }

        return Ok(());
    };

    let path = match which {
        DirKind::Config => paths.config_dir(),
        DirKind::Data => paths.data_dir(),
        DirKind::State => paths.state_dir(),
    };

    writeln!(out, "{}", path.display()).into_diagnostic()
}
