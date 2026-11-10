use std::{error::Error, fmt::Display};

/// Information to create a new entry within the log system
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct NewEntry {
    description: Description,
}

impl NewEntry {
    /// Create a new Entry from an already-validated [`Description`]
    pub fn new(description: Description) -> Self {
        Self { description }
    }

    /// Current description value for the entry
    #[must_use]
    pub fn description(&self) -> &Description {
        &self.description
    }
}

/// Validated, single line description
///
/// A verified string that has no leading whitespace, trailing whitespace, or control characters
/// contained within it.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Description(String);

#[derive(Debug, Eq, PartialEq, Clone)]
pub enum DescriptionError {
    Empty,
    ControlCharacter(char),
}

impl Error for DescriptionError {}

impl Display for DescriptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DescriptionError::Empty => f.write_str("Description after trimming is empty"),
            DescriptionError::ControlCharacter(c) => {
                write!(f, "Description contains invalid escape character: {}", c)
            }
        }
    }
}

impl Description {
    /// Takes a string to attempt creating a verified [`Description`] from it.
    ///
    /// # Errors
    ///
    /// - [`DescriptionError::Empty`]: After trimming the input the value results in an empty string
    /// - [`DescriptionError::ControlCharacter`]: The input contains a control character (\n, \t, ect.)
    pub fn new(input: impl AsRef<str>) -> Result<Self, DescriptionError> {
        let trimmed_input = input.as_ref().trim();
        if trimmed_input.is_empty() {
            return Err(DescriptionError::Empty);
        }

        if let Some(c) = trimmed_input.chars().find(|c| c.is_control()) {
            return Err(DescriptionError::ControlCharacter(c));
        }

        Ok(Self(trimmed_input.to_owned()))
    }

    #[must_use]
    fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for Description {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(&self.0)
    }
}

impl TryFrom<&str> for Description {
    type Error = DescriptionError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Description::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_TEST_STRING: &[&str; 3] = &[
        "Test Entry Description",
        "Hello world!",
        "\n\tTest     with whitespace \n\n\n",
    ];
    const WHITESPACE_ONLY_STRINGS: &[&str; 3] = &["\n\t  \n\t  \t", "", "   "];
    const CONTROL_CHARACTER_STRINGS: &[(&str, char)] = &[
        ("\n\tTest  \n\tDescription  \t", '\n'),
        ("Test\tDescription", '\t'),
    ];

    #[test]
    fn creates_with_valid_description() {
        for input in VALID_TEST_STRING {
            let desc_input = Description::new(input).unwrap();

            assert_eq!(desc_input.as_str(), input.trim(), "input: {input:?}");
        }
    }

    #[test]
    fn fails_when_empty_or_whitespace_only() {
        for input in WHITESPACE_ONLY_STRINGS {
            assert_eq!(
                Description::new(input),
                Err(DescriptionError::Empty),
                "Expected error, received value for input: {input:?}"
            );
        }
    }

    #[test]
    fn fails_when_there_are_control_characters() {
        for (input, expected_report) in CONTROL_CHARACTER_STRINGS {
            assert_eq!(
                Description::new(*input),
                Err(DescriptionError::ControlCharacter(*expected_report)),
                "Expected error, received value for input, expected reported {expected_report}: {input:?}"
            );
        }
    }

    #[test]
    fn try_from_creates_with_valid_description() {
        for input in VALID_TEST_STRING {
            let desc_input = Description::try_from(*input).unwrap();

            assert_eq!(desc_input.as_str(), input.trim(), "input: {input:?}");
        }
    }

    #[test]
    fn try_from_fails_when_empty_or_whitespace_only() {
        for input in WHITESPACE_ONLY_STRINGS {
            assert_eq!(
                Description::try_from(*input),
                Err(DescriptionError::Empty),
                "Expected error, received value for input: {input:?}"
            );
        }
    }

    #[test]
    fn try_from_fails_when_there_are_control_characters() {
        for (input, expected_report) in CONTROL_CHARACTER_STRINGS {
            assert_eq!(
                Description::try_from(*input),
                Err(DescriptionError::ControlCharacter(*expected_report)),
                "Expected error, received value for input, expected reported {expected_report}: {input:?}"
            );
        }
    }

    #[test]
    fn exposes_provided_description() {
        let desc = Description::new("Test Description").unwrap();
        let entry = NewEntry::new(desc.clone());

        assert_eq!(entry.description(), &desc);
    }
}
