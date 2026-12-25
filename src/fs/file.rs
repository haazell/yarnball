use super::{ReadError, ReadErrorKind};
use std::{fs, path::Path};
use serde::de::DeserializeOwned;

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
