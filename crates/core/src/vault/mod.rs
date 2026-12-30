mod blends;
mod board;
mod checks;
mod comments;
mod ideas;
mod search;
mod topics;

use std::collections::HashSet;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::store::{Entry, Store};
use crate::{Result, path, text, time};

pub use blends::{Change, Cover, Origin};
pub use board::Added;

#[derive(Clone)]
pub struct Vault {
    store: Arc<dyn Store>,
}

struct Page {
    name: String,
    text: String,
}

impl Vault {
    pub fn open(store: Arc<dyn Store>) -> Result<Self> {
        store.mkdir(path::IDEAS)?;
        Ok(Self { store })
    }

    pub fn text(&self, path: &str) -> Result<String> {
        self.store.read(path)
    }

    fn json<T: DeserializeOwned>(&self, path: &str) -> Option<T> {
        serde_json::from_str(&self.store.read(path).ok()?).ok()
    }

    fn save(&self, path: &str, value: &impl Serialize) -> Result<()> {
        let mut text = serde_json::to_string_pretty(value)?;
        text.push('\n');
        self.store.write(path, text.as_bytes())
    }

    fn refresh(&self, path: &str, text: &str) -> Result<()> {
        if self.store.read(path).is_ok_and(|current| current == text) {
            return Ok(());
        }
        self.store.write(path, text.as_bytes())
    }

    fn bin(&self, slug: &str, rest: &[&str]) -> String {
        let stamp = time::iso(time::now()).replace([':', '.'], "-");
        let room = format!("{stamp}-{slug}");
        let away = |name: &str| path::join(&[&[path::TRASH, name], rest].concat());
        let mut names = std::iter::once(room.clone()).chain((2..).map(|n| format!("{room}-{n}")));
        let free = names.find(|name| !self.store.exists(&away(name)));
        away(&free.unwrap_or(room))
    }

    fn lodge(&self, dir: &str, name: &str, data: &[u8]) -> Result<String> {
        let (base, ext) = path::split(name);
        let base: String = text::slug(base)
            .unwrap_or_default()
            .chars()
            .take(40)
            .collect();
        let base = if base.is_empty() { "imagem" } else { &base };
        let ext = if ext.is_empty() { "png" } else { ext }.to_lowercase();
        let name = text::unique_file(&format!("{base}.{ext}"), &self.taken(dir)?);
        self.store.write(&path::join(&[dir, &name]), data)?;
        Ok(name)
    }

    fn taken(&self, path: &str) -> Result<HashSet<String>> {
        Ok(self
            .store
            .list(path)?
            .into_iter()
            .map(|entry| entry.name)
            .collect())
    }

    fn pages(&self, dir: &str, ext: &str) -> Result<Vec<Page>> {
        let entries = self.store.list(dir)?.into_iter();
        let wanted = entries.filter(|entry| !entry.dir && path::ext(&entry.name) == ext);
        let read = |entry: Entry| {
            let text = self.store.read(&path::join(&[dir, &entry.name]))?;
            Ok(Page {
                name: entry.name,
                text,
            })
        };
        wanted.map(read).collect()
    }
}
