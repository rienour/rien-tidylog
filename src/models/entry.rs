use std::{error::Error, fmt::Display};

use crate::models::{description, timestamp};

/// Information to create a new entry within the log system
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct NewEntry {
    description: description::Description,
}

impl NewEntry {
    /// Create a new Entry from an already-validated [`description::Description`]
    pub fn new(description: description::Description) -> Self {
        Self { description }
    }

    /// Current description value for the entry
    #[must_use]
    pub fn description(&self) -> &description::Description {
        &self.description
    }
}

/// Information on a pre-existing entry within the log system
#[derive(Debug)]
pub struct Entry {
    timestamp: timestamp::Timestamp,
    description: description::Description,
}

impl TryFrom<String> for Entry {
    type Error = EntryError;

    /// Attempts to read a raw string into an [`Entry`]
    ///
    /// This function handles attempting to read the raw string representation of an entry into a
    /// structured format with all fields validated. An [`Entry`] is intended to be a tab delimited
    /// string for a single entry.
    ///
    /// # Errors
    ///
    /// - [`EntryError::MissingTimestamp`] when there is an empty string or no value for the first element.
    /// - [`EntryError::MissingDescription`] when there is an empty string or no value for the first element.
    /// - [`EntryError::InvalidTimestamp`] when the read value for the timestamp cannot be parsed
    /// into a timestamp
    /// - [`EntryError::InvalidDescription`] when the read value for the description does not meet
    /// the validation rules. See [`crate::models::description::DescriptionError`]
    /// - [`EntryError::MalformedEntryLine`] when there is extra fields left after reading the
    /// required elements
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let mut split_value = value.split("\t");

        let timestamp = split_value.next().ok_or(EntryError::MissingTimestamp)?;
        if timestamp.is_empty() {
            return Err(EntryError::MissingTimestamp);
        }

        let description = split_value.next().ok_or(EntryError::MissingDescription)?;
        if split_value.next().is_some() {
            return Err(EntryError::MalformedEntryLine);
        }

        let timestamp =
            timestamp::Timestamp::try_from(timestamp).map_err(|_| EntryError::InvalidTimestamp)?;
        let description = description::Description::try_from(description)
            .map_err(|_| EntryError::InvalidDescription)?;

        Ok(Entry {
            timestamp,
            description,
        })
    }
}

impl Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\t{}", &self.timestamp, &self.description)
    }
}

#[derive(Debug, PartialEq)]
pub enum EntryError {
    InvalidTimestamp,
    MissingTimestamp,
    InvalidDescription,
    MissingDescription,
    MalformedEntryLine,
}

impl Error for EntryError {}

impl Display for EntryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntryError::InvalidTimestamp => f.write_str("Invalid Timestamp"),
            EntryError::MissingTimestamp => f.write_str("Timestamp input missing"),
            EntryError::InvalidDescription => f.write_str("Invalid Description"),
            EntryError::MissingDescription => f.write_str("Description input missing"),
            EntryError::MalformedEntryLine => f.write_str("Entry line malformed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_provided_description() {
        let desc = description::Description::new("Test Description").unwrap();
        let entry = NewEntry::new(desc.clone());

        assert_eq!(entry.description(), &desc);
    }

    #[test]
    fn reads_entry_from_valid_string() {
        let input = String::from("172010292302\tTest Item");
        assert!(
            Entry::try_from(input.to_string()).is_ok(),
            "Expected: {:?} to successful read from string",
            input
        );
    }

    #[test]
    fn fails_to_read_invalid_entry() {
        let test_cases = [
            ("", EntryError::MissingTimestamp),
            ("-1000\tTest Description", EntryError::InvalidTimestamp),
            ("-10", EntryError::MissingDescription),
            ("1700000000", EntryError::MissingDescription),
            ("17000000000\t", EntryError::InvalidDescription),
            ("17000000000\t\n\n", EntryError::InvalidDescription),
        ];

        for (input, expected_err) in test_cases {
            let result = Entry::try_from(input.to_string());
            assert!(
                result.is_err(),
                "Expected: {:?} to error, but was ok",
                input
            );

            let result_err = result.unwrap_err();
            assert_eq!(
                result_err, expected_err,
                "Expected: {input:?} to have {expected_err}, but got {result_err}"
            );
        }
    }
}
