use std::ffi::OsString;

use crate::commands::cli::CliError;

pub trait Parse {
    fn parse(input: Vec<OsString>) -> Result<Self, CliError>
    where
        Self: Sized;
}
