use std::{error::Error, fmt::Display, num::ParseIntError, time::SystemTime};

#[derive(Debug)]
pub struct Timestamp(u128);

impl Timestamp {
    /// Create a new timestamp instance of the current time
    ///
    /// Timestamp for when the entry was added to the system.
    ///
    /// # Errors
    ///
    /// - [`std::time::SystemTimeError`]
    pub fn new() -> Self {
        Self(
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_millis(),
        )
    }
}

impl Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.0.to_string().as_str())
    }
}

#[derive(Debug)]
pub enum TimestampError {
    ParsingError(ParseIntError),
}

impl Display for TimestampError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TimestampError::ParsingError(err) => write!(f, "Unable to parse timestamp: {err}"),
        }
    }
}

impl Error for TimestampError {}

impl TryFrom<&str> for Timestamp {
    type Error = TimestampError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = value
            .parse()
            .map_err(|err| TimestampError::ParsingError(err))?;

        Ok(Self(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_creates_the_timestamp() {}

    #[test]
    fn try_from_is_successful_on_valid_string() {
        for input in ["0", "17000000000"] {
            assert!(Timestamp::try_from(input).is_ok())
        }
    }

    #[test]
    fn try_from_fails_on_invalid_string() {
        for input in ["-1", "Hello world!"] {
            assert!(Timestamp::try_from(input).is_err())
        }
    }
}
