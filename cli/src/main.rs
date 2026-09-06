mod cli;
// mod tui; // implement later
use std::process::ExitCode;

use clap::Parser;
pub use cli::GeoElanCli;

fn main() -> ExitCode {
    let cli = GeoElanCli::parse();

    match cli.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            println!("(!) GeoELAN exited with error: {err}");
            ExitCode::FAILURE
        },
    }
}
