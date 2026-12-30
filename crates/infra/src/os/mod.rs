use std::path::PathBuf;
use std::{env, io};

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
pub use windows::*;

const WINDOW: &str = "mocha-window";

fn beside() -> io::Result<PathBuf> {
    let file = format!("{WINDOW}{}", env::consts::EXE_SUFFIX);
    Ok(env::current_exe()?.with_file_name(file))
}
