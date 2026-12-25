pub(crate) mod file;
pub(crate) mod dir;

use std::{path::PathBuf, io};
use thiserror::Error;
use miette::Diagnostic;

/// A [`ReadErrorKind`] with the path attached for diagnostics.
#[derive(Debug, Error, Diagnostic)]
#[error("failed to read `{path}`")]
pub(crate) struct ReadError {
    #[source]
    #[diagnostic_source]
    pub kind: ReadErrorKind,
    pub path: PathBuf,
}

#[derive(Debug, Error, Diagnostic)]
pub(crate) enum ReadErrorKind {
    #[error(transparent)]
    #[diagnostic(code(fs::read::io))]
    Io(#[from] io::Error),

    #[error("invalid JSON")]
    #[diagnostic(code(fs::read::json))]
    Json(#[from] serde_json::Error),

    #[error("invalid TOML")]
    #[diagnostic(code(fs::read::toml))]
    Toml(#[from] toml::de::Error),
}

/// A [`ReadErrorKind`] with the path attached for diagnostics.
#[derive(Debug, Error, Diagnostic)]
#[error("failed to write `{path}`")]
pub(crate) struct WriteError {
    #[source]
    #[diagnostic_source]
    pub kind: WriteErrorKind,
    pub path: PathBuf,
}

#[derive(Debug, Error, Diagnostic)]
pub(crate) enum WriteErrorKind {
    #[error(transparent)]
    #[diagnostic(code(fs::write::io))]
    Io(#[from] io::Error),

    #[error(transparent)]
    #[diagnostic(code(fs::write::json))]
    Json(#[from] serde_json::Error),
}
