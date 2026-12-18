use std::{env, error::Error, ffi::OsString, fmt::Display};

use crate::{
    commands::{
        add::AddArgs, command::Command, dispatch::DispatchResult, parse::Parse, show::ShowArgs,
    },
    models::{description, tag},
    storage,
};

#[derive(Debug)]
pub enum CliError {
    MissingCommand,
    MalformedCommandArgs,
    InvalidCommandArgs(String),
    InvalidCommand(String),
    FailedParse(String),
    StorageError(storage::StorageError),
    TagError(tag::TagError),
    DescriptionError(description::DescriptionError),
    StringConversionFailure(OsString),
}

impl Error for CliError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self {
            CliError::StorageError(err) => Some(err),
            CliError::TagError(err) => Some(err),
            CliError::DescriptionError(err) => Some(err),
            _ => None,
        }
    }
}

impl Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::MissingCommand => f.write_str("No command provided for the application"),
            CliError::InvalidCommand(provided) => write!(
                f,
                "Invalid command provided for the application: {provided}"
            ),
            CliError::InvalidCommandArgs(msg) => {
                write!(f, "Options provided for command invalid: {msg}")
            }
            CliError::MalformedCommandArgs => f.write_str("Options provided for command malformed"),
            CliError::FailedParse(msg) => {
                write!(f, "Failed to parse command with provided arguments: {msg}")
            }
            CliError::StorageError(e) => {
                if e.source().is_some() {
                    write!(f, "Error: {e}\nCaused by: {}", e.source().unwrap())
                } else {
                    write!(f, "Error: {e}")
                }
            }
            CliError::TagError(e) => {
                if e.source().is_some() {
                    write!(f, "Error: {e}\nCaused by: {}", e.source().unwrap())
                } else {
                    write!(f, "Error: {e}")
                }
            }
            CliError::DescriptionError(e) => {
                if e.source().is_some() {
                    write!(f, "Error: {e}\nCaused by: {}", e.source().unwrap())
                } else {
                    write!(f, "Error: {e}")
                }
            }
            CliError::StringConversionFailure(e) => {
                write!(f, "Unable to convert \"{e:?}\" into string")
            }
        }
    }
}

fn parse(input: &mut impl Iterator<Item = OsString>) -> Result<Command, CliError> {
    let command = input.next().ok_or(CliError::MissingCommand)?;

    let parsed_command = command
        .into_string()
        .map_err(|err| CliError::StringConversionFailure(err))?;
    match parsed_command.as_str() {
        "add" => Ok(Command::Add {
            args: AddArgs::parse(input.collect())?,
        }),
        "list" => Ok(Command::List),
        "show" => Ok(Command::Show {
            args: ShowArgs::parse(input.collect())?,
        }),
        input => Err(CliError::InvalidCommand(input.to_string())),
    }
}

pub fn process_cli_request() -> Result<DispatchResult, CliError> {
    let mut arguments = env::args_os().skip(1);
    let command = parse(&mut arguments)?;

    command.dispatch()
}
