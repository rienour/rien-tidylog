mod cli;
mod models;
mod storage;

fn main() {
    match cli::process_cli_request() {
        Ok(cli::DispatchResult::AddResult) => println!("Added successfully"),
        Ok(cli::DispatchResult::ListResult) => println!("Listed successfully"),
        Err(err) => eprintln!("{err}"),
    }
}
