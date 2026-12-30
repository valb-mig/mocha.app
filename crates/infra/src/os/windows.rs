use std::env;
use std::ffi::OsString;
use std::io::{self, PipeReader, PipeWriter};
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use windows::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation};

pub const BROWSERS: [&str; 3] = ["chrome.exe", "msedge.exe", "brave.exe"];

use super::APART;

const HIDDEN: u32 = 0x0800_0000;
const ROOTS: [&str; 3] = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];
const INSTALLS: [&str; 4] = [
    r"Google\Chrome\Application\chrome.exe",
    r"Chromium\Application\chrome.exe",
    r"BraveSoftware\Brave-Browser\Application\brave.exe",
    r"Microsoft\Edge\Application\msedge.exe",
];

pub fn config() -> Option<PathBuf> {
    env::var_os("APPDATA").map(PathBuf::from)
}

pub fn browsers() -> Vec<PathBuf> {
    let roots: Vec<PathBuf> = ROOTS
        .iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .collect();
    let places = INSTALLS
        .iter()
        .flat_map(|install| roots.iter().map(move |root| root.join(install)));
    places.collect()
}

pub fn launch(
    browser: &Path,
    args: &[String],
    _profile: &Path,
) -> io::Result<(Child, PipeReader, PipeWriter)> {
    let (commands, writer) = io::pipe()?;
    let (reader, replies) = io::pipe()?;
    let handles = format!(
        "{},{}",
        share(commands.as_raw_handle())?,
        share(replies.as_raw_handle())?
    );
    let child = Command::new(browser)
        .args(args)
        .arg(format!("--remote-debugging-io-pipes={handles}"))
        .creation_flags(HIDDEN)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok((child, reader, writer))
}

fn share(handle: RawHandle) -> io::Result<usize> {
    unsafe { SetHandleInformation(HANDLE(handle), HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT)? };
    Ok(handle as usize)
}

pub fn data() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn cache() -> PathBuf {
    data()
}

pub fn apart(args: &[OsString]) -> io::Result<()> {
    Command::new(env::current_exe()?)
        .args(args)
        .env(APART, "1")
        .creation_flags(HIDDEN)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}
