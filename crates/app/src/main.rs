mod bridge;
mod cli;
mod mcp;
mod report;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    if mocha_infra::bridge::called(env::args().skip(1)) {
        return bridge::run();
    }
    cli::run()
}
