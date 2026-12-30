use std::env;
use std::io::{self, PipeReader, PipeWriter};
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
