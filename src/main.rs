mod commands;
mod models;
mod storage;

fn main() {
    match commands::cli::process_cli_request() {
        Ok(commands::dispatch::DispatchResult::AddResult) => println!("Added successfully"),
        Ok(commands::dispatch::DispatchResult::ListResult) => println!("Listed successfully"),
        Ok(commands::dispatch::DispatchResult::ShowResult) => println!("Showed successfully"),
        Err(err) => eprintln!("{err}"),
    }
}
