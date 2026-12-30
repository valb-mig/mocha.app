use crate::idea::{Idea, Kind, Meta};
use crate::{Error, Result, Vault, path, text, time};

const FIRST: &str = "Visão geral";

impl Vault {
    pub fn ideas(&self) -> Result<Vec<Idea>> {
        let entries = self.store.list(path::IDEAS)?.into_iter();
        let dirs = entries.filter(|entry| entry.dir && !entry.name.starts_with('.'));
        let mut ideas: Vec<Idea> = dirs.filter_map(|dir| self.idea(&dir.name).ok()).collect();
        ideas.sort_by(|a, b| b.updated.cmp(&a.updated));
        Ok(ideas)
    }

    pub fn idea(&self, slug: &str) -> Result<Idea> {
        let meta = self.meta(slug)?;
        let topics = self.topics(slug)?;
        let versions = self.versions(slug)?;
        let mut newest = topics.iter().map(|topic| topic.mtime).fold(0.0, f64::max);
        for version in &versions {
            let entries = self.store.list(&path::blend(slug, *version))?;
            newest = entries
                .iter()
                .map(|entry| entry.mtime)
                .fold(newest, f64::max);
        }
        Ok(Idea {
            slug: slug.to_owned(),
            name: meta.name,
            kind: meta.kind,
            created: meta.created_at,
            updated: meta.updated_at.max(time::iso(newest)),
            topics: topics.len(),
            versions,
        })
    }

    pub fn create(&self, name: &str, kind: Kind) -> Result<Idea> {
        let name = Some(name.trim())
            .filter(|name| !name.is_empty())
            .unwrap_or("Nova ideia");
        let base = text::slug(name).unwrap_or_else(|| "ideia".into());
        let slug = text::unique(&base, &self.taken(path::IDEAS)?, "-");
        let now = time::iso(time::now());
        let meta = Meta {
            name: name.to_owned(),
            kind,
            created_at: now.clone(),
            updated_at: now,
            topics: vec![FIRST.into()],
        };
        self.save(&path::meta(&slug), &meta)?;
        self.store.write(&path::topic(&slug, FIRST), b"")?;
        self.store.mkdir(&path::blends(&slug))?;
        self.idea(&slug)
    }

    pub(super) fn meta(&self, slug: &str) -> Result<Meta> {
        let path = path::meta(slug);
        if self.store.exists(&path) {
            let read = serde_json::from_str(&self.store.read(&path)?);
            return read.map_err(|_| Error(format!("ideia.json inválido em {slug}")));
        }
        if !self.store.exists(&path::idea(slug)) {
            return Err(Error(format!("ideia não encontrada: {slug}")));
        }
        let now = time::iso(time::now());
        Ok(Meta {
            name: slug.to_owned(),
            kind: Kind::default(),
            created_at: now.clone(),
            updated_at: now,
            topics: Vec::new(),
        })
    }

    pub(super) fn touch(&self, slug: &str) -> Result<()> {
        self.amend(slug, |_| {})
    }

    pub(super) fn amend(&self, slug: &str, change: impl FnOnce(&mut Meta)) -> Result<()> {
        let mut meta = self.meta(slug)?;
        change(&mut meta);
        meta.updated_at = time::iso(time::now());
        self.save(&path::meta(slug), &meta)
    }

    pub(super) fn versions(&self, slug: &str) -> Result<Vec<u32>> {
        let entries = self.store.list(&path::blends(slug))?.into_iter();
        let dirs = entries.filter(|entry| entry.dir);
        let mut versions: Vec<u32> = dirs.filter_map(|dir| path::version(&dir.name)).collect();
        versions.sort_unstable_by(|a, b| b.cmp(a));
        Ok(versions)
    }
}
