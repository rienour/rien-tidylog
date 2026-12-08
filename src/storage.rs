use std::{
    error::Error,
    fmt::Display,
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, ErrorKind, Write},
};

use crate::models::{entry, timestamp::Timestamp};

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
    FileReadError(std::io::Error),
    EmptyFile,
    VersionMismatch(String),
    // TODO: Update utilization of error to add more meta data to aid with debugging
    ParseLineError,
}

impl Error for StorageError {}

impl Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::FileError(value) => write!(f, "{value}"),
            StorageError::FileReadError(value) => write!(f, "{value}"),
            StorageError::EmptyFile => write!(f, "Log file is empty"),
            StorageError::VersionMismatch(version) => {
                write!(f, "Incompatible Log File version: {version}")
            }
            StorageError::ParseLineError => write!(f, "Unable to parse a line in the file"),
        }
    }
}

/// Handles checking what the next entry should be in the storage file
///
/// The log file will attempt to be opened to read the content to find the last line. The last line
/// in the file will then be processed to find the information from the entry. If the file exists,
/// but has no entries, then the first ID will be returned.
///
/// # Errors
///
/// - Failing to open a file that isn't a non-existent file results in [`StorageError::FileError`]
/// - Failing to find a line in the file results in [`StorageError::ParseLineError`]
/// - Failing to parse the last line in the file to a valid entry results in
/// [`StorageError::ParseLineError`]
fn get_next_id() -> Result<u32, StorageError> {
    let file = match File::open(LOG_FILE_NAME) {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(0),
        Err(err) => {
            return Err(StorageError::FileError(err));
        }
    };
    let last_line = BufReader::new(file)
        .lines()
        .last()
        .ok_or(StorageError::ParseLineError)?
        .map_err(|err| StorageError::FileError(err))?;

    if last_line == file_header_line() {
        return Ok(0);
    }

    Ok(entry::Entry::try_from(last_line)
        .map_err(|_| StorageError::ParseLineError)?
        .id()
        + 1)
}

/// Handles adding an entry to the log with the relevant information
///
/// A log file will be opened, or created and the header added if it doesn't exist, to handle
/// writing the new entry information to.
///
/// # Errors
///
/// - Wraps all file related errors in [`StorageError::FileError`] for now
pub fn append_entry(entry: &entry::NewEntry) -> Result<(), StorageError> {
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

    writeln!(
        file,
        "{}\t{}\t{}\t{}",
        get_next_id().unwrap(),
        Timestamp::new(),
        entry
            .tags()
            .iter()
            .map(|item| item.to_string())
            .collect::<Vec<String>>()
            .join(","),
        entry.description(),
    )
    .map_err(|err| StorageError::FileError(err))
}

/// Gets the list of items present in the log
///
/// A log file will attempt to be opened and read. The contents of the file will be read to print
/// out the list of log lines in the file.
///
/// # Errors
///
/// - File related errors for opening are wrapped in [`StorageError::FileError`]
/// - File Read related errors are wrapped in [`StorageError::FileReadError`]
/// - Reading an empty log file returns a [`StorageError::EmptyFile`]
/// - Unable to parse one of the lines in the file returns a [`StorageError::ParseLineError`] (empty
/// line, failure to meet invariant logic)
/// - If the header is an incompatible version of the package [`StorageError::VersionMismatch`]
pub fn list_entries() -> Result<Vec<entry::Entry>, StorageError> {
    let file = File::open(LOG_FILE_NAME).map_err(StorageError::FileError)?;

    let mut log_line_buffer = BufReader::new(file).lines();

    let header = log_line_buffer
        .next()
        .ok_or(StorageError::EmptyFile)?
        .map_err(StorageError::FileReadError)?;

    if header != file_header_line() {
        return Err(StorageError::VersionMismatch(header.to_string()));
    }

    Ok(log_line_buffer
        .into_iter()
        .map(|item| {
            item.map_err(|_| StorageError::ParseLineError)
                .and_then(|test| {
                    entry::Entry::try_from(test).map_err(|_| StorageError::ParseLineError)
                })
        })
        .collect::<Result<Vec<entry::Entry>, _>>()?)
}
