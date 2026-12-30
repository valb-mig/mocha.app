use std::env;
use std::ffi::OsString;
use std::io::{self, PipeReader, PipeWriter};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub const BROWSERS: [&str; 7] = [
    "google-chrome-stable",
    "google-chrome",
    "chromium",
    "chromium-browser",
    "brave-browser",
    "brave",
    "microsoft-edge",
];

use super::APART;

const WRAP: &str = r#"profile=$1; shift
"$@" 3<&0 4>&1 </dev/null >/dev/null 2>&1
rm -rf "$profile""#;

pub fn config() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return Some(env::home_dir()?.join("Library/Application Support"));
    }
    let given = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute());
    given.or_else(|| Some(env::home_dir()?.join(".config")))
}

pub fn browsers() -> Vec<PathBuf> {
    Vec::new()
}

pub fn launch(
    browser: &Path,
    args: &[String],
    profile: &Path,
) -> io::Result<(Child, PipeReader, PipeWriter)> {
    let (commands, writer) = io::pipe()?;
    let (reader, replies) = io::pipe()?;
    let child = Command::new("sh")
        .args(["-c", WRAP, "mocha"])
        .arg(profile)
        .arg(browser)
        .args(args)
        .stdin(commands)
        .stdout(replies)
        .stderr(Stdio::null())
        .spawn()?;
    Ok((child, reader, writer))
}

pub fn data() -> PathBuf {
    folder("XDG_DATA_HOME", ".local/share")
}

pub fn cache() -> PathBuf {
    folder("XDG_CACHE_HOME", ".cache")
}

fn folder(name: &str, usual: &str) -> PathBuf {
    let given = env::var_os(name)
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute());
    given.unwrap_or_else(|| env::home_dir().unwrap_or_default().join(usual))
}

pub fn apart(args: &[OsString]) -> io::Result<()> {
    Command::new(env::current_exe()?)
        .args(args)
        .env(APART, "1")
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}
