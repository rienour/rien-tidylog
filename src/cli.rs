use std::{env, error::Error, ffi::OsString, fmt::Display};

use crate::{
    models::{description, entry},
    storage,
};

// TODO: Update errors from other types to pass original error with source
#[derive(Debug)]
pub enum CliError {
    MissingCommand,
    MalformedCommandArgs,
    InvalidCommandArgs,
    InvalidCommand(String),
    FailedDispatch,
    FailedParse,
}

impl Error for CliError {}

impl Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::MissingCommand => f.write_str("No command provided for the application"),
            CliError::InvalidCommand(provided) => write!(
                f,
                "Invalid command provided for the application: {provided}"
            ),
            CliError::InvalidCommandArgs => f.write_str("Options provided for command invalid"),
            CliError::MalformedCommandArgs => f.write_str("Options provided for command malformed"),
            CliError::FailedDispatch => {
                f.write_str("Failed to dispatch command with provided arguments")
            }
            CliError::FailedParse => f.write_str("Failed to parse command with provided arguments"),
        }
    }
}

enum Command {
    Add { args: AddArgs },
    List,
}

struct AddArgs {
    description: description::Description,
}

impl Parse for AddArgs {
    fn parse(input: Vec<OsString>) -> Result<Self, CliError> {
        let [argument] = input.as_slice() else {
            return Err(CliError::InvalidCommandArgs);
        };

        let formatted_argument = argument.to_str().ok_or(CliError::MalformedCommandArgs)?;

        let description = description::Description::new(formatted_argument)
            .map_err(|_| CliError::MalformedCommandArgs)?;

        Ok(Self { description })
    }
}

trait Parse {
    fn parse(input: Vec<OsString>) -> Result<Self, CliError>
    where
        Self: Sized;
}

pub enum DispatchResult {
    AddResult,
    ListResult,
}

impl Command {
    fn dispatch(self) -> Result<DispatchResult, CliError> {
        match self {
            Command::Add { args } => {
                let new_entry = entry::NewEntry::new(args.description);

                storage::append_entry(&new_entry).map_err(|_| CliError::FailedDispatch)?;
                Ok(DispatchResult::AddResult)
            }
            Command::List => {
                storage::list_entries()
                    .map_err(|_| CliError::FailedDispatch)?
                    .iter()
                    // TODO: Investigate options for more dynamic write outputs?
                    .for_each(|item| println!("{:?}", item));

                Ok(DispatchResult::ListResult)
            }
        }
    }
}

fn parse(input: &mut impl Iterator<Item = OsString>) -> Result<Command, CliError> {
    let command = input.next().ok_or(CliError::MissingCommand)?;

    let parsed_command = command.into_string().map_err(|_| CliError::FailedParse)?;
    match parsed_command.as_str() {
        "add" => Ok(Command::Add {
            args: AddArgs::parse(input.collect())?,
        }),
        "list" => Ok(Command::List),
        input => Err(CliError::InvalidCommand(input.to_string())),
    }
}

pub fn process_cli_request() -> Result<DispatchResult, CliError> {
    let mut arguments = env::args_os().skip(1);
    let command = parse(&mut arguments)?;

    command.dispatch()
}
