use crate::commands::{cli, parse::Parse};

pub struct ShowArgs {
    pub(crate) entry_id: usize,
}

impl ShowArgs {
    // Creates a new set of arguments for the show command.
    fn new(id: usize) -> Self {
        Self { entry_id: id }
    }
}

impl Parse for ShowArgs {
    fn parse(input: Vec<std::ffi::OsString>) -> Result<Self, cli::CliError> {
        let mut test_input = input.iter();
        let Some(entry_id) = test_input
            .next()
            .ok_or(cli::CliError::InvalidCommandArgs(
                "Command expected arguments, but one were provided".to_owned(),
            ))?
            .to_str()
        else {
            todo!()
        };

        if test_input.next().is_some() {
            return Err(cli::CliError::InvalidCommandArgs(
                "Excessive arguments provided. Expected one, received many".to_owned(),
            ));
        }

        Ok(ShowArgs {
            entry_id: entry_id.parse().map_err(|err| {
                cli::CliError::FailedParse(
                    format!("Unable to parse provided ID. Expected number > 0, received {entry_id} ({err:?})")
                        .to_owned(),
                )
            })?,
        })
    }
}
