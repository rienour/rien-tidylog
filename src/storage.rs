use std::{
    error::Error,
    fmt::Display,
    fs::OpenOptions,
    io::{ErrorKind, Write},
};

use crate::entry::Entry;

// TODO: Move to environment variable or argument?
const LOG_FILE_NAME: &str = "/tmp/test.txt";

fn file_header_line() -> String {
    format!(
        "{} {}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION_MAJOR"),
    )
}

#[derive(Debug)]
pub enum StorageError {
    FileError(std::io::Error),
}

impl Error for StorageError {}

impl Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::FileError(value) => write!(f, "{value}"),
        }
    }
}

/// Handles adding an entry to the log with the relevant information
///
/// A log file will be opened, or created and the header added if it doesn't exist, to handle
/// writing the new entry information to.
///
/// # Errors
///
/// - Wraps all file related errors in [`StorageError::FileError`] for now
pub fn append_entry(entry: &Entry) -> Result<(), StorageError> {
    let mut file = match OpenOptions::new()
        .create_new(true)
        .append(true)
        .open(LOG_FILE_NAME)
    {
        Ok(mut created_file) => {
            writeln!(created_file, "{}", file_header_line())
                .map_err(|err| StorageError::FileError(err))?;
            created_file
        }
        Err(err) if err.kind() == ErrorKind::AlreadyExists => OpenOptions::new()
            .append(true)
            .open(LOG_FILE_NAME)
            .map_err(|err| StorageError::FileError(err))?,
        Err(err) => {
            return Err(StorageError::FileError(err));
        }
    };

    writeln!(file, "{}", entry.description()).map_err(|err| StorageError::FileError(err))
}
