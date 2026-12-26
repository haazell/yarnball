use std::{marker::PhantomData, fmt::{self, Formatter, Display}, str::FromStr};
use thiserror::Error;
use miette::Diagnostic;
use serde_with::{SerializeDisplay, DeserializeFromStr};

/// An ID uniquely naming an item across all mods.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    SerializeDisplay,
    DeserializeFromStr,
)]
pub(crate) struct Id<T> {
    pub namespace: Namespace,
    pub name: Name<T>,
}

impl<T> Display for Id<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.namespace, self.name)
    }
}

impl<T> FromStr for Id<T> {
    type Err = IdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (namespace, slug) = s
            .split_once(':')
            .ok_or(IdError::MissingColon)?;

        let namespace = namespace.parse::<Namespace>().map_err(IdError::Namespace)?;
        let slug = slug.parse::<Name<T>>().map_err(IdError::Name)?;

        Ok(Self { namespace, name: slug })
    }
}

/// The error returned when a string is not a valid [`Id`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum IdError {
    #[error("expected `namespace:name`")]
    #[diagnostic(code(id::missing_colon))]
    MissingColon,

    #[error("invalid namespace")]
    Namespace(
        #[source]
        #[diagnostic_source]
        SlugError,
    ),
    
    #[error("invalid name")]
    Name(
        #[source]
        #[diagnostic_source]
        SlugError,
    ),
}

/// A slug uniquely naming a mod.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    SerializeDisplay,
    DeserializeFromStr,
)]
pub(crate) struct Namespace(Slug);

impl Display for Namespace {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Namespace {
    type Err = SlugError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<Slug>().map(Self)
    }
}

/// A slug uniquely naming an item of kind `T` within its namespace.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    SerializeDisplay,
    DeserializeFromStr,
)]
pub(crate) struct Name<T> {
    slug: Slug,
    _marker: PhantomData<fn() -> T>,
}

impl<T> Display for Name<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.slug.fmt(f)
    }
}

impl<T> FromStr for Name<T> {
    type Err = SlugError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<Slug>().map(|slug| Self { slug, _marker: PhantomData })
    }
}

/// An identifier made of `a-z`, `0-9` and `-`.
/// 
/// It cannot start with `-`, end with `-`, or contain `--`.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    SerializeDisplay,
    DeserializeFromStr,
)]
struct Slug(Box<str>);

impl Display for Slug {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Slug {
    type Err = SlugError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(SlugError::Empty);
        }

        if s.starts_with('-') {
            return Err(SlugError::LeadingHyphen);
        }

        if let Some(c) = s
            .chars()
            .find(|&c| !c.is_ascii_lowercase() && !c.is_ascii_digit() && c != '-')
        {
            return Err(SlugError::InvalidChar(c));
        }

        if s.ends_with('-') {
            return Err(SlugError::TrailingHyphen);
        }

        if s.contains("--") {
            return Err(SlugError::DoubleHyphen);
        }

        Ok(Self(s.into()))
    }
}

/// The error returned when a string is not a valid slug.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum SlugError {
    #[error("must not be empty")]
    #[diagnostic(code(id::slug::empty))]
    Empty,

    #[error("invalid character {0:?}, expected a-z, 0-9, or '-'")]
    #[diagnostic(code(id::slug::invalid_char))]
    InvalidChar(char),

    #[error("must not start with '-'")]
    #[diagnostic(code(id::slug::leading_hyphen))]
    LeadingHyphen,

    #[error("must not end with '-'")]
    #[diagnostic(code(id::slug::trailing_hyphen))]
    TrailingHyphen,

    #[error("must not contain \"--\"")]
    #[diagnostic(code(id::slug::double_hyphen))]
    DoubleHyphen,
}

#[cfg(test)]
mod tests {
    use super::{Id, IdError, Slug, SlugError};

    #[test]
    fn round_trips() {
        let id = "core:kitten";
        assert_eq!(id.parse::<Id<()>>().unwrap().to_string(), id);
    }

    #[test]
    fn rejects_missing_colon() {
        assert_eq!("core".parse::<Id<()>>(), Err(IdError::MissingColon));
    }
    
    #[test]
    fn rejects_extra_colons_after_the_first() {
        assert_eq!(
            "core:kitten:meow".parse::<Id<()>>(),
            Err(IdError::Name(SlugError::InvalidChar(':'))),
        );
    }

    #[test]
    fn rejects_invalid_namespace_separately_from_invalid_name() {
        assert_eq!(
            "Core:kitten".parse::<Id<()>>(),
            Err(IdError::Namespace(SlugError::InvalidChar('C'))),
        );
        assert_eq!(
            "core:Kitten".parse::<Id<()>>(),
            Err(IdError::Name(SlugError::InvalidChar('K'))),
        );
    }

    #[test]
    fn slug_rejects_empty() {
        assert_eq!("".parse::<Slug>(), Err(SlugError::Empty));
    }

    #[test]
    fn slug_rejects_invalid_char() {
        for c in "A_ é:".chars() {
            let s = format!("co{c}re");
            assert_eq!(s.parse::<Slug>(), Err(SlugError::InvalidChar(c)));
        }
    }

    #[test]
    fn slug_rejects_leading_hyphen() {
        assert_eq!("-core".parse::<Slug>(), Err(SlugError::LeadingHyphen));
    }

    #[test]
    fn slug_rejects_trailing_hyphen() {
        assert_eq!("core-".parse::<Slug>(), Err(SlugError::TrailingHyphen));
    }

    #[test]
    fn slug_rejects_double_hyphen() {
        for s in ["co--re", "co---re", "co----re"] {
            assert_eq!(s.parse::<Slug>(), Err(SlugError::DoubleHyphen));
        }
    }

    #[test]
    fn slug_accepts_leading_digits() {
        for digit in '0'..='9' {
            assert!(digit.to_string().parse::<Slug>().is_ok());
        }
    }
}
