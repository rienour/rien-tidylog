mod cli;
mod entry;
mod storage;

fn main() {
    cli::process_cli_request().unwrap();
}
