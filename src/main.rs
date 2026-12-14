mod commands;
mod models;
mod storage;

fn main() {
    match commands::cli::process_cli_request() {
        Ok(commands::dispatch::DispatchResult::AddResult) => println!("Added successfully"),
        Ok(commands::dispatch::DispatchResult::ListResult) => println!("Listed successfully"),
        Err(err) => eprintln!("{err}"),
    }
}
