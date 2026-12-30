use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use std::{env, fs, io};

use mocha_core::store::{Entry, Store};
use mocha_core::{Error, Result, path};
use serde_json::Value;

use crate::os;

const APP: &str = "app.mocha.desktop";

pub struct Disk {
    root: PathBuf,
}

impl Disk {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn place(&self, path: &str) -> PathBuf {
        path.split('/')
            .filter(|part| !part.is_empty())
            .fold(self.root.clone(), |at, part| at.join(part))
    }

    fn inside(&self, path: &str) -> Result<PathBuf> {
        Ok(self.place(&path::within("", path)?))
    }

    fn roomy(&self, path: &str) -> Result<PathBuf> {
        let path = self.inside(path)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(path)
    }
}

pub fn vault() -> Result<PathBuf> {
    if let Some(given) = env::var_os("MOCHA_VAULT").filter(|given| !given.is_empty()) {
        return Ok(std::path::absolute(given)?);
    }
    let chosen = os::config()
        .and_then(|dir| fs::read_to_string(dir.join(APP).join("config.json")).ok())
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|config| config["vault"].as_str().map(PathBuf::from))
        .filter(|vault| !vault.as_os_str().is_empty());
    let home = || Some(env::home_dir()?.join("Mocha"));
    chosen
        .or_else(home)
        .ok_or_else(|| Error::new("não achei a sua pasta pessoal: defina MOCHA_VAULT"))
}

fn millis(meta: &fs::Metadata) -> f64 {
    let modified = meta
        .modified()
        .ok()
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    modified.unwrap_or_default().as_secs_f64() * 1000.0
}

fn mirror(from: &Path, to: &Path) -> io::Result<()> {
    if !from.is_dir() {
        return fs::copy(from, to).map(drop);
    }
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        mirror(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

impl Store for Disk {
    fn read(&self, path: &str) -> Result<String> {
        Ok(String::from_utf8_lossy(&self.bytes(path)?).into_owned())
    }

    fn bytes(&self, path: &str) -> Result<Vec<u8>> {
        fs::read(self.inside(path)?).map_err(|error| Error(format!("{path}: {error}")))
    }

    fn write(&self, path: &str, data: &[u8]) -> Result<()> {
        Ok(fs::write(self.roomy(path)?, data)?)
    }

    fn list(&self, path: &str) -> Result<Vec<Entry>> {
        let read = match fs::read_dir(self.inside(path)?) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            read => read?,
        };
        let mut entries: Vec<Entry> = read
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let meta = fs::metadata(entry.path()).ok()?;
                Some(Entry {
                    name: entry.file_name().into_string().ok()?,
                    dir: meta.is_dir(),
                    mtime: millis(&meta),
                    size: meta.len(),
                })
            })
            .collect();
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(entries)
    }

    fn exists(&self, path: &str) -> bool {
        self.inside(path).is_ok_and(|path| path.exists())
    }

    fn mkdir(&self, path: &str) -> Result<()> {
        Ok(fs::create_dir_all(self.inside(path)?)?)
    }

    fn rename(&self, from: &str, to: &str) -> Result<()> {
        Ok(fs::rename(self.inside(from)?, self.roomy(to)?)?)
    }

    fn copy(&self, from: &str, to: &str) -> Result<()> {
        Ok(mirror(&self.inside(from)?, &self.roomy(to)?)?)
    }

    fn remove(&self, path: &str) -> Result<()> {
        let path = self.inside(path)?;
        let gone = if path.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        match gone {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }
}
