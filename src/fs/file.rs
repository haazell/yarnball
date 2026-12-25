use super::{ReadError, ReadErrorKind, WriteError, WriteErrorKind};
use std::{fs, path::{Path, PathBuf}, io::{self, Write as _}};
use thiserror::Error;
use miette::Diagnostic;
use serde::{Serialize, de::DeserializeOwned};
use tempfile::NamedTempFile;

/// Reads the file at `path` and deserializes it as JSON.
pub(crate) fn read_json<P, T>(path: P) -> Result<T, ReadError>
where
    P: AsRef<Path>,
    T: DeserializeOwned,
{
    read(path.as_ref(), |s| Ok(serde_json::from_str(s)?))
}

/// Reads the file at `path` and deserializes it as TOML.
pub(crate) fn read_toml<P, T>(path: P) -> Result<T, ReadError>
where
    P: AsRef<Path>,
    T: DeserializeOwned,
{
    read(path.as_ref(), |s| Ok(toml::from_str(s)?))
}

fn read<T, P>(path: &Path, parse: P) -> Result<T, ReadError>
where
    P: FnOnce(&str) -> Result<T, ReadErrorKind>,
{
    fn inner<T, P>(path: &Path, parse: P) -> Result<T, ReadErrorKind>
    where
        P: FnOnce(&str) -> Result<T, ReadErrorKind>,
    {
        let s = fs::read_to_string(path)?;
        parse(&s)
    }

    inner(path, parse)
        .map_err(|kind| ReadError { kind, path: path.to_owned() })
}

/// Serializes `value` as JSON and writes it to `path`.
/// 
/// This will create a file if it does not exist, and will entirely replace
/// its contents if it does.
pub(crate) fn write_json<P, T>(path: P, value: &T) -> Result<(), WriteError>
where
    P: AsRef<Path>,
    T: Serialize,
{
    fn inner<T>(path: &Path, value: &T) -> Result<(), WriteErrorKind>
    where
        T: Serialize,
    {
        let s = serde_json::to_string_pretty(value)?;
        write_atomic(path, s.as_bytes())?;
        Ok(())
    }

    let path = path.as_ref();
    inner(path, value)
        .map_err(|kind| WriteError { kind, path: path.to_owned() })
}

fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
     let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };

    let mut temp = NamedTempFile::new_in(dir)?;
    temp.write_all(contents)?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;

    Ok(())
}

/// Removes the file at `path`.
pub(crate) fn remove<P>(path: P) -> Result<(), RemoveError>
where
    P: AsRef<Path>,
{
    let path = path.as_ref();
    fs::remove_file(path)
        .map_err(|source| RemoveError { source, path: path.to_owned() })
}

/// Wraps an [`io::Error`] with the path passed to [`remove`] attached
/// for diagnostics.
#[derive(Debug, Error, Diagnostic)]
#[error("failed to remove `{path}`")]
#[diagnostic(code(fs::file::remove))]
pub(crate) struct RemoveError {
    #[source]
    pub source: io::Error,
    pub path: PathBuf,
}
