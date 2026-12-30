mod cli;
mod desk;
mod mcp;
mod report;

use std::process::ExitCode;

fn main() -> ExitCode {
    cli::run()
}
