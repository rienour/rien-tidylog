use std::{error::Error, fmt::Display};

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Tag(String);

impl Tag {
    pub fn new(input: impl AsRef<str>) -> Result<Self, TagError> {
        let trimmed_input = input.as_ref();
        if trimmed_input.trim().is_empty() {
            return Err(TagError::Empty);
        }

        if let Some(c) = input.as_ref().chars().find(|c| !c.is_alphanumeric()) {
            return Err(TagError::InvalidCharacter(c));
        }

        Ok(Tag(trimmed_input.to_owned()))
    }
}

impl Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(&self.0)
    }
}

impl TryFrom<&str> for Tag {
    type Error = TagError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Tag::new(value)
    }
}

#[derive(Debug, PartialEq)]
pub enum TagError {
    Empty,
    InvalidCharacter(char),
}

impl Error for TagError {}

impl Display for TagError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TagError::Empty => write!(f, "Tag after trimming whitespace is empty"),
            TagError::InvalidCharacter(c) => write!(
                f,
                "Tag contains at least one invalid non-alphanumeric character. First invalid character found: {c:?}"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_TEST_STRING: &[&str; 5] = &["TestTag", "123Tag", "validtag", "ALLCAPS", "94875"];
    const INVALID_TEST_STRING: &[(&str, char)] = &[
        ("12\nas", '\n'),
        ("asdf_", '_'),
        ("!", '!'),
        ("Hello World", ' '),
        ("lower\t\n", '\t'),
        ("lower\t\nan", '\t'),
        ("\t\nTEST\n", '\t'),
    ];
    const WHITESPACE_ONLY_STRINGS: &[&str; 3] = &["\n\t  \n\t  \t", "", "   "];

    #[test]
    fn creates_with_valid_tag() {
        for input in VALID_TEST_STRING {
            let tag = Tag::new(input);
            assert!(
                tag.is_ok(),
                "Expected {input} to be okay, but received error: {tag:?}"
            );
        }
    }

    #[test]
    fn try_from_succeeds_with_valid_input() {
        for input in VALID_TEST_STRING {
            let tag = Tag::try_from(*input);
            assert!(
                tag.is_ok(),
                "Expected {input:?} to be okay, but received error: {tag:?}"
            )
        }
    }

    #[test]
    fn fails_with_invalid_character() {
        for (input, expected_char) in INVALID_TEST_STRING {
            assert!(
                Tag::new(input).is_err_and(|err| err == TagError::InvalidCharacter(*expected_char)),
                "Expected {input:?} to error, but instead was ok"
            );
        }
    }

    #[test]
    fn try_from_fails_with_invalid_input() {
        for (input, expected_char) in INVALID_TEST_STRING {
            assert!(
                Tag::try_from(*input)
                    .is_err_and(|err| err == TagError::InvalidCharacter(*expected_char)),
                "Expected {input:?} to error, but instead was ok"
            );
        }
    }

    #[test]
    fn fails_when_trimmed_is_empty() {
        for input in WHITESPACE_ONLY_STRINGS {
            assert!(
                Tag::new(input).is_err_and(|err| err == TagError::Empty),
                "Expected {input:?} to error, but instead was ok"
            );
        }
    }

    #[test]
    fn try_from_fails_when_trimmed_is_empty() {
        for input in WHITESPACE_ONLY_STRINGS {
            assert!(
                Tag::try_from(*input).is_err_and(|err| err == TagError::Empty),
                "Expected {input:?} to error, but instead was ok"
            );
        }
    }
}
