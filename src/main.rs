mod cli;
mod entry;
mod storage;

fn main() {
    match cli::process_cli_request() {
        Ok(cli::DispatchResult::AddResult) => println!("Added successfully"),
        Err(err) => eprintln!("{err}"),
    }
}
