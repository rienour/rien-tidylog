use std::{env, error::Error, ffi::OsString, fmt::Display};

use crate::{
    models::{
        description::{self, DescriptionError},
        entry, tag,
    },
    storage,
};

// TODO: Update errors from other types to pass original error with source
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

enum Command {
    Add { args: AddArgs },
    List,
}

struct AddArgs {
    description: description::Description,
    tags: Vec<tag::Tag>,
}

struct AddArgsBuilder {
    description: Option<description::Description>,
    tags: Vec<tag::Tag>,
}

impl AddArgsBuilder {
    /// Creates a new builder for the AddArguments to allow processed without requiring all
    /// invariants be met at construction time
    pub fn new() -> Self {
        AddArgsBuilder {
            description: None,
            tags: vec![],
        }
    }

    /// Attempts to set the description to a nwe value with the provided input
    ///
    /// # Errors
    /// - When the description is invalid [`description::DescriptionError`]
    pub fn try_with_description(
        &mut self,
        input: impl AsRef<str>,
    ) -> Result<&Self, DescriptionError> {
        self.description = Some(description::Description::new(input)?);

        Ok(self)
    }

    /// Indicates whether the build already has a description value or not.
    pub fn has_description(&self) -> bool {
        self.description != Option::None
    }

    /// Attempts to add a tag value with the provided input.
    ///
    /// # Errors
    /// - When the input for the tag is invalid [`tag::TagError`]
    pub fn try_add_tag(&mut self, input: impl AsRef<str>) -> Result<&Self, tag::TagError> {
        self.tags.push(tag::Tag::new(input)?);

        Ok(self)
    }

    pub fn build(self) -> Result<AddArgs, CliError> {
        if let Some(desc) = self.description {
            Ok(AddArgs {
                description: desc,
                tags: self.tags,
            })
        } else {
            Err(CliError::InvalidCommandArgs(
                "Add command attempted to be built without description".to_owned(),
            ))
        }
    }
}

impl Parse for AddArgs {
    fn parse(input: Vec<OsString>) -> Result<Self, CliError> {
        if input.is_empty() {
            return Err(CliError::InvalidCommandArgs(
                "Command expected arguments, but none were provided".to_owned(),
            ));
        };

        let mut args_builder = AddArgsBuilder::new();
        let mut arg_iter = input.iter();
        while let Some(arg) = arg_iter.next() {
            let str_arg = arg.to_str().ok_or(CliError::FailedParse(format!(
                "Unable to read arg to string: {arg:?}"
            )))?;
            if str_arg == "--tag" {
                let tag_value = arg_iter
                    .next()
                    .ok_or(CliError::FailedParse("Missing tag input".to_owned()))?;
                args_builder
                    .try_add_tag(
                        tag_value
                            .to_str()
                            // TODO: Fix to be the right error
                            .ok_or(CliError::FailedParse("".to_owned()))?,
                    )
                    .map_err(|err| CliError::TagError(err))?;
            } else if args_builder.has_description() {
                return Err(CliError::MalformedCommandArgs);
            } else {
                args_builder
                    .try_with_description(str_arg)
                    .map_err(|err| CliError::DescriptionError(err))?;
            }
        }

        Ok(args_builder.build()?)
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
                let new_entry = entry::NewEntry::new(args.description, args.tags);

                storage::append_entry(&new_entry).map_err(|err| CliError::StorageError(err))?;
                Ok(DispatchResult::AddResult)
            }
            Command::List => {
                storage::list_entries()
                    .map_err(|err| CliError::StorageError(err))?
                    .iter()
                    // TODO: Investigate options for more dynamic write outputs?
                    .for_each(|item| println!("{item}"));

                Ok(DispatchResult::ListResult)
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
        input => Err(CliError::InvalidCommand(input.to_string())),
    }
}

pub fn process_cli_request() -> Result<DispatchResult, CliError> {
    let mut arguments = env::args_os().skip(1);
    let command = parse(&mut arguments)?;

    command.dispatch()
}
