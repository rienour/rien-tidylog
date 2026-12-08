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
            Err(CliError::InvalidCommandArgs)
        }
    }
}

impl Parse for AddArgs {
    fn parse(input: Vec<OsString>) -> Result<Self, CliError> {
        if input.is_empty() {
            return Err(CliError::InvalidCommandArgs);
        };

        let mut args_builder = AddArgsBuilder::new();
        let mut arg_iter = input.iter();
        while let Some(arg) = arg_iter.next() {
            let str_arg = arg.to_str().ok_or(CliError::FailedParse)?;
            if str_arg == "--tag" {
                let tag_value = arg_iter.next().ok_or(CliError::FailedParse)?;
                args_builder
                    .try_add_tag(tag_value.to_str().ok_or(CliError::FailedParse)?)
                    .map_err(|_err| CliError::MalformedCommandArgs)?;
            } else if args_builder.has_description() {
                return Err(CliError::MalformedCommandArgs);
            } else {
                args_builder
                    .try_with_description(str_arg)
                    .map_err(|_| CliError::InvalidCommandArgs)?;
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

                storage::append_entry(&new_entry).map_err(|_| CliError::FailedDispatch)?;
                Ok(DispatchResult::AddResult)
            }
            Command::List => {
                storage::list_entries()
                    .map_err(|_| CliError::FailedDispatch)?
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
