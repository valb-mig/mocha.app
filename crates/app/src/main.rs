mod cli;
mod desk;
mod mcp;
mod report;
mod window;

use std::process::ExitCode;

fn main() -> ExitCode {
    cli::run()
}
