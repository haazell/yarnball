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

/// Lists the paths of the entries in the directory at `path`, in sorted order.
pub(crate) fn list<P>(path: P) -> Result<Vec<PathBuf>, ListError>
where
    P: AsRef<Path>,
{
    fn inner(path: &Path) -> io::Result<Vec<PathBuf>> {
        let mut paths = fs::read_dir(path)?
            .into_iter()
            .map(|result| result.map(|entry| entry.path()))
            .collect::<io::Result<Vec<_>>>()?;

        paths.sort();
        Ok(paths)
    }

    let path = path.as_ref();
    inner(path).map_err(|source| ListError { source, path: path.to_owned() })
}

/// Wraps an [`io::Error`] with the path passed to [`list`] attached for diagnostics.
#[derive(Debug, Error, Diagnostic)]
#[error("failed to list `{path}`")]
#[diagnostic(code(fs::dir::list))]
pub(crate) struct ListError {
    #[source]
    pub source: io::Error,
    pub path: PathBuf,
}
