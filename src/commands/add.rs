use std::ffi::OsString;

use crate::{
    commands::{cli::CliError, parse::Parse},
    models::{
        description::{self, DescriptionError},
        tag,
    },
};
pub struct AddArgs {
    pub(crate) description: description::Description,
    pub(crate) tags: Vec<tag::Tag>,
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

    /// Attempts to set the description to a new value with the provided input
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
                    .try_add_tag(tag_value.to_str().ok_or(CliError::FailedParse(
                        "Failed to convert tag to string".to_owned(),
                    ))?)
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
