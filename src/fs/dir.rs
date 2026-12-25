use std::{fs, io, path::{Path, PathBuf}};
use thiserror::Error;
use miette::Diagnostic;

/// Recursively creates the directory at `path` and all of its parent components
/// if they are missing.
pub(crate) fn create_all<P>(path: P) -> Result<(), CreateAllError>
where
    P: AsRef<Path>,
{
    let path = path.as_ref();
    fs::create_dir_all(path)
        .map_err(|source| CreateAllError { source, path: path.to_owned() })
}

/// Wraps an [`io::Error`] with the path passed to [`create_all`] attached
/// for diagnostics.
#[derive(Debug, Error, Diagnostic)]
#[error("failed to create `{path}`")]
#[diagnostic(code(fs::dir::create_all))]
pub(crate) struct CreateAllError {
    #[source]
    pub source: io::Error,
    pub path: PathBuf,
}
