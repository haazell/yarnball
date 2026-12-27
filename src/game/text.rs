use std::{fmt::{self, Formatter, Display}, str::FromStr};
use thiserror::Error;
use serde_with::{SerializeDisplay, DeserializeFromStr};

/// A player-facing name.
/// 
/// This must:
/// - be non-blank
/// - have no leading or trailing whitespace
/// - contain no control characters
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay, DeserializeFromStr)]
pub(crate) struct DisplayName {
    line: Text,
}

impl Display for DisplayName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.line.fmt(f)
    }
}

impl FromStr for DisplayName {
    type Err = DisplayNameError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let line = s.parse::<Text>()?;
        let trimmed = s.trim();

        if trimmed.is_empty() {
            return Err(DisplayNameError::Blank);
        }

        if trimmed != s {
            return Err(DisplayNameError::SurroundingWhitespace);
        }

        Ok(Self { line })
    }
}

/// The error returned when a string is not a valid [`DisplayName`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum DisplayNameError {
    #[error("must not be blank")]
    Blank,

    #[error("must not have surrounding whitespace")]
    SurroundingWhitespace,

    #[error(transparent)]
    Line(#[from] TextError),
}

/// A player-facing description of one or more lines.
/// 
/// The first line must not be blank, and no line may contain control characters.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay, DeserializeFromStr)]
pub(crate) struct Description {
    first: Text,
    rest: Box<[Text]>,
}

impl Description {
    /// Returns an adapter that formats only the first line.
    #[must_use]
    pub fn first_line(&self) -> FirstLine<'_> {
        FirstLine { description: self }
    }
}

impl Display for Description {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.first)?;

        for line in &self.rest {
            write!(f, "\n{line}")?;
        }

        Ok(())
    }
}

impl FromStr for Description {
    type Err = DescriptionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines().map(Text::from_str);

        let first = lines
            .next()
            .ok_or(DescriptionError::BlankFirstLine)?
            .map_err(|source| DescriptionError::Text { source, line: 1 })?;

        if first.is_blank() {
            return Err(DescriptionError::BlankFirstLine);
        }

        let rest = lines
            .zip(2..) // the first line was 1
            .map(|(text, line)| text.map_err(|source| DescriptionError::Text { source, line }))
            .collect::<Result<Box<[_]>, _>>()?;

        Ok(Self { first, rest })
    }
}

/// An adapter that formats only the first line of a [`Description`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct FirstLine<'a> {
    description: &'a Description,
}

impl Display for FirstLine<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.description.first.fmt(f)
    }
}

/// The error returned when a string is not a valid [`Description`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum DescriptionError {
    #[error("first line must be non-blank")]
    BlankFirstLine,

    #[error("invalid text on line {line}")]
    Text {
        #[source]
        source: TextError,

        /// 1-based line number.
        line: usize,
    }
}

/// Player-facing text with no control characters, which would break the
/// terminal's layout.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay, DeserializeFromStr)]
struct Text(Box<str>);

impl Text {
    fn is_blank(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl Display for Text {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Text {
    type Err = TextError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((i, character)) = s
            .chars()
            .enumerate()
            .find(|&(_, c)| c.is_control())
        {
            return Err(TextError { character, column: i + 1 });
        }

        Ok(Self(s.into()))
    }
}

/// The error returned when a string contains a control character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid character {character:?} at column {column}, expected a non-control character")]
pub(crate) struct TextError {
    pub character: char,

    /// 1-based position of [`character`](Self::character), counted in
    /// [`char`]s, not bytes.
    pub column: usize,
}

#[cfg(test)]
mod tests {
    use super::{DisplayName, DisplayNameError, Description, DescriptionError, Text, TextError};

    #[test]
    fn display_name_rejects_blank() {
        for blank in ["", "   "] {
            assert_eq!(
                blank.parse::<DisplayName>(),
                Err(DisplayNameError::Blank),
            );
        }
    }

    #[test]
    fn display_name_rejects_surrounding_whitespace() {
        for s in [" cat", "cat ", " cat "] {
            assert_eq!(
                s.parse::<DisplayName>(),
                Err(DisplayNameError::SurroundingWhitespace),
            );
        }
    }

    #[test]
    fn description_rejects_blank_first_line() {
        for s in ["", "  ", "\ncat"] {
            assert_eq!(
                s.parse::<Description>(),
                Err(DescriptionError::BlankFirstLine),
            );
        }
    }

    #[test]
    fn description_error_reports_the_bad_line() {
        assert_eq!(
            "cat\nmeow\n\t".parse::<Description>(),
            Err(DescriptionError::Text {
                source: TextError { character: '\t', column: 1 },
                line: 3,
            }),
        );
    }

    #[test]
    fn description_allows_blank_lines_after_the_first() {
        assert!("cat\n\nmeow".parse::<Description>().is_ok());
    }

    #[test]
    fn text_rejects_control_characters() {
        for control in "\0\n\t\r".chars() {
            assert_eq!(
                control.to_string().parse::<Text>(),
                Err(TextError { character: control, column: 1 }),
            )
        }
    }

    #[test]
    fn text_error_column_counts_chars_not_bytes() {
        assert_eq!(
            "é\t".parse::<Text>(),
            Err(TextError { character: '\t', column: 2 }),
        );
    }
}
