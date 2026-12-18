use std::{
    error::Error,
    fmt::Display,
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, ErrorKind, Write},
};

use crate::{
    models::{entry, timestamp::Timestamp},
    storage::StorageError::FileError,
};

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
pub(crate) struct ParseLineError {
    line_number: usize,
    context: String,
}

#[derive(Debug)]
pub enum StorageError {
    FileError(std::io::Error),
    EmptyFile,
    VersionMismatch(String),
    ParseLineError(ParseLineError),
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match *self {
            FileError(ref err) => Some(err),
            _ => None,
        }
    }
}

impl Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::FileError(value) => write!(f, "{value}"),
            StorageError::EmptyFile => write!(f, "Log file is empty"),
            StorageError::VersionMismatch(version) => {
                write!(f, "Incompatible Log File version: {version}")
            }
            StorageError::ParseLineError(ParseLineError {
                line_number,
                context,
            }) => {
                write!(
                    f,
                    "Unable to parse a line in the file. See line {line_number}\nContext: {context}"
                )
            }
        }
    }
}

/// Takes an enumerable tuple and attempts to convert the information to an entry.
///
/// The item will attempt to be processed into an Entry. The item will be a processed result that
/// can mean there is or isn't a string available to process, which will then be attempted to
/// process from the String to a validated entry.
///
/// # Errors
/// - [`crate::storage::StorageError::ParseLineError`] when the item cannot be read or the item
/// cannot be converted to an entry.
fn enumerable_to_entry(item: (usize, io::Result<String>)) -> Result<entry::Entry, StorageError> {
    let line_number = item.0 + 1;
    item.1
        .map_err(|err| {
            StorageError::ParseLineError(ParseLineError {
                line_number,
                context: err.to_string(),
            })
        })
        .and_then(|test| {
            entry::Entry::try_from(test).map_err(|err| {
                StorageError::ParseLineError(ParseLineError {
                    line_number,
                    context: err.to_string(),
                })
            })
        })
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
/// - Failing to parse the last line when it is the first line returns a
/// [`StorageError::HeaderParseError`]
fn get_next_id() -> Result<u32, StorageError> {
    let file = match File::open(LOG_FILE_NAME) {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(0),
        Err(err) => {
            return Err(StorageError::FileError(err));
        }
    };
    let line_buffer = BufReader::new(file).lines().enumerate();
    let Some((idx, last_line)) = line_buffer.last() else {
        return Err(StorageError::EmptyFile);
    };

    let last_line = last_line.map_err(|err| StorageError::FileError(err))?;
    if last_line == file_header_line() {
        return Ok(0);
    }

    Ok(entry::Entry::try_from(last_line)
        .map_err(|err| {
            StorageError::ParseLineError(ParseLineError {
                line_number: idx + 1,
                context: err.to_string(),
            })
        })?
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
        .map_err(StorageError::FileError)?;

    if header != file_header_line() {
        return Err(StorageError::VersionMismatch(header.to_string()));
    }

    Ok(log_line_buffer
        .into_iter()
        .enumerate()
        .map(enumerable_to_entry)
        .collect::<Result<Vec<entry::Entry>, _>>()?)
}

/// Attempts to find an try in the log based on the given id.
///
/// The log file will attempt to be opened and read. On a successful open the contents will be read
/// to find the
pub fn show_entry(entry_id: usize) -> Result<Option<entry::Entry>, StorageError> {
    let file = File::open(LOG_FILE_NAME).map_err(StorageError::FileError)?;

    let mut log_line_buffer = BufReader::new(file).lines();

    let header = log_line_buffer
        .next()
        .ok_or(StorageError::EmptyFile)?
        .map_err(StorageError::FileError)?;

    if header != file_header_line() {
        return Err(StorageError::VersionMismatch(header.to_string()));
    }

    for item in log_line_buffer.enumerate() {
        let entry = enumerable_to_entry(item)?;
        if entry.id() == entry_id as u32 {
            return Ok(Some(entry));
        }
    }

    Ok(None)
}
