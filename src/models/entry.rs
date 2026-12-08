use std::{error::Error, fmt::Display};

use crate::models::{description, tag, timestamp};

/// Information to create a new entry within the log system
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct NewEntry {
    description: description::Description,
    tags: Vec<tag::Tag>,
}

impl NewEntry {
    /// Create a new Entry from an already-validated [`description::Description`]
    pub fn new(description: description::Description, tags: Vec<tag::Tag>) -> Self {
        Self { description, tags }
    }

    /// Current description value for the entry
    #[must_use]
    pub fn description(&self) -> &description::Description {
        &self.description
    }

    /// Current tags value for the entry
    #[must_use]
    pub fn tags(&self) -> &Vec<tag::Tag> {
        &self.tags
    }
}

/// Information on a pre-existing entry within the log system
#[derive(Debug)]
pub struct Entry {
    id: u32,
    timestamp: timestamp::Timestamp,
    description: description::Description,
    tags: Vec<tag::Tag>,
}

impl Entry {
    pub fn id(self) -> u32 {
        self.id
    }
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

        let id = split_value.next().ok_or(EntryError::MissingId)?;
        if id.is_empty() {
            return Err(EntryError::MissingId);
        }

        let timestamp = split_value.next().ok_or(EntryError::MissingTimestamp)?;
        if timestamp.is_empty() {
            return Err(EntryError::MissingTimestamp);
        }

        // TODO: Update to the proper error
        let tags = split_value.next().ok_or(EntryError::MissingTag)?;

        let description = split_value.next().ok_or(EntryError::MissingDescription)?;
        if split_value.next().is_some() {
            return Err(EntryError::MalformedEntryLine);
        }

        let id: u32 = id.parse().map_err(|_| EntryError::InvalidId)?;
        let timestamp =
            timestamp::Timestamp::try_from(timestamp).map_err(|_| EntryError::InvalidTimestamp)?;

        // TODO: Investigate better options (try_fold is an option, but only available on nightly)
        let processed_tags = if tags.is_empty() {
            vec![]
        } else {
            let mut agg_tags = vec![];
            for tag in tags.split(',').into_iter() {
                let new_tag = tag::Tag::try_from(tag).map_err(|_| EntryError::InvalidTag)?;
                agg_tags.push(new_tag);
            }

            agg_tags
        };

        let description = description::Description::try_from(description)
            .map_err(|_| EntryError::InvalidDescription)?;

        Ok(Entry {
            id,
            timestamp,
            tags: processed_tags,
            description,
        })
    }
}

impl Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}\t{}\t{}\t{}",
            &self.id,
            &self.timestamp,
            &self
                .tags
                .iter()
                .map(|item| item.to_string())
                .collect::<Vec<String>>()
                .join(","),
            &self.description
        )
    }
}

#[derive(Debug, PartialEq)]
pub enum EntryError {
    InvalidId,
    MissingId,
    InvalidTimestamp,
    MissingTimestamp,
    InvalidDescription,
    MissingDescription,
    InvalidTag,
    MissingTag,
    MalformedEntryLine,
}

impl Error for EntryError {}

impl Display for EntryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntryError::InvalidId => f.write_str("Invalid Id"),
            EntryError::MissingId => f.write_str("Id input missing"),
            EntryError::InvalidTimestamp => f.write_str("Invalid Timestamp"),
            EntryError::MissingTimestamp => f.write_str("Timestamp input missing"),
            EntryError::InvalidDescription => f.write_str("Invalid Description"),
            EntryError::MissingDescription => f.write_str("Description input missing"),
            EntryError::InvalidTag => f.write_str("Invalid Tag"),
            EntryError::MissingTag => f.write_str("Tag input missing"),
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
        let entry = NewEntry::new(desc.clone(), vec![]);

        assert_eq!(entry.description(), &desc);
    }

    #[test]
    fn reads_entry_from_valid_string() {
        let input = String::from("12\t172010292302\t\tTest Item");
        assert!(
            Entry::try_from(input.to_string()).is_ok(),
            "Expected: {:?} to successful read from string",
            input
        );
    }

    #[test]
    fn fails_to_read_invalid_entry() {
        let test_cases = [
            ("", EntryError::MissingId),
            (
                "-1000\t170000000\t\tTest Descibing Id",
                EntryError::InvalidId,
            ),
            ("10", EntryError::MissingTimestamp),
            ("1\t-1000\t\tTest Description", EntryError::InvalidTimestamp),
            ("35\t-10\t", EntryError::MissingDescription),
            ("12\t1700000000\t", EntryError::MissingDescription),
            ("90\t17000000000\ttest\t", EntryError::InvalidDescription),
            ("91\t17000000000\t\t\n\n", EntryError::InvalidDescription),
            ("90\t17000000000\ttest!\t", EntryError::InvalidTag),
            ("91\t17000000000", EntryError::MissingTag),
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
