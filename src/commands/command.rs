use crate::{
    commands::{add::AddArgs, cli::CliError, dispatch::DispatchResult, show::ShowArgs},
    models::entry,
    storage,
};

pub enum Command {
    Add { args: AddArgs },
    Show { args: ShowArgs },
    List,
}

impl Command {
    pub fn dispatch(self) -> Result<DispatchResult, CliError> {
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
            Command::Show { args } => {
                if let Some(entry) =
                    storage::show_entry(args.entry_id).map_err(CliError::StorageError)?
                {
                    println!("{entry}",);
                } else {
                    println!("No entry with id {} found", args.entry_id);
                }
                Ok(DispatchResult::ShowResult)
            }
        }
    }
}
