#![cfg_attr(windows, windows_subsystem = "windows")]

use std::env;
use std::process::ExitCode;

use mocha::desk::Desk;
use mocha::window::{self, Place};

fn main() -> ExitCode {
    let desk = match Desk::open() {
        Ok(desk) => desk,
        Err(error) => {
            eprintln!("mocha: {error}");
            return ExitCode::FAILURE;
        }
    };
    window::run(desk, env::args().nth(1).map_or(Place::Home, Place::Idea));
    ExitCode::SUCCESS
}
