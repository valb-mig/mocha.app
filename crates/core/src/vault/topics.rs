use std::collections::{HashMap, HashSet};

use crate::idea::Topic;
use crate::{Result, Vault, path, text, time};

impl Vault {
    pub fn topics(&self, slug: &str) -> Result<Vec<Topic>> {
        let entries = self.store.list(&path::briefing(slug))?.into_iter();
        let pages = entries.filter(|entry| !entry.dir && path::ext(&entry.name) == "md");
        let title = |name: &str| path::split(name).0.to_owned();
        let mut found: HashMap<_, _> = pages
            .map(|entry| (title(&entry.name), entry.mtime))
            .collect();
        let mut topics = Vec::new();
        for title in self.meta(slug)?.topics {
            if let Some(mtime) = found.remove(&title) {
                topics.push(Topic {
                    path: path::topic(slug, &title),
                    title,
                    mtime,
                });
            }
        }
        let loose = found.into_iter();
        let mut loose: Vec<Topic> = loose
            .map(|(title, mtime)| Topic {
                path: path::topic(slug, &title),
                title,
                mtime,
            })
            .collect();
        loose.sort_by(|a, b| text::compare(&a.title, &b.title));
        topics.extend(loose);
        Ok(topics)
    }

    pub fn briefing(&self, slug: &str) -> Result<String> {
        let told = self.topics(slug)?.into_iter().map(|topic| {
            let body = self.store.read(&topic.path)?;
            Ok(format!("## {}\n\n{}\n", topic.title, body.trim()))
        });
        Ok(told.collect::<Result<Vec<_>>>()?.join("\n"))
    }

    pub fn sketches(&self, slug: &str) -> Result<Vec<String>> {
        let dir = path::join(&[&path::briefing(slug), "assets"]);
        let entries = self.store.list(&dir)?.into_iter();
        let images = entries.filter(|entry| !entry.dir && path::is_image(&entry.name));
        let mut paths: Vec<_> = images
            .map(|image| path::join(&[&dir, &image.name]))
            .collect();
        paths.sort();
        Ok(paths)
    }

    pub fn sketch(&self, slug: &str, name: &str, data: &[u8]) -> Result<String> {
        let dir = path::join(&[&path::briefing(slug), "assets"]);
        Ok(format!("assets/{}", self.lodge(&dir, name, data)?))
    }

    pub fn new_topic(&self, slug: &str) -> Result<Topic> {
        let taken = self.titles(slug)?;
        self.write_topic(slug, &text::unique("Sem título", &taken, " "), "")
    }

    pub fn rename_topic(&self, slug: &str, from: &str, to: &str) -> Result<String> {
        let wanted = text::file(to);
        if wanted == from {
            return Ok(wanted);
        }
        let mut taken = self.titles(slug)?;
        taken.remove(from);
        let title = text::unique(&wanted, &taken, " ");
        self.store
            .rename(&path::topic(slug, from), &path::topic(slug, &title))?;
        self.amend(slug, |meta| {
            match meta.topics.iter_mut().find(|topic| *topic == from) {
                Some(topic) => topic.clone_from(&title),
                None => meta.topics.push(title.clone()),
            }
        })?;
        Ok(title)
    }

    pub fn trash_topic(&self, slug: &str, title: &str) -> Result<()> {
        let stamp = time::iso(time::now()).replace([':', '.'], "-");
        let away = path::join(&[
            path::TRASH,
            &format!("{stamp}-{slug}"),
            &format!("{title}.md"),
        ]);
        self.store.rename(&path::topic(slug, title), &away)?;
        self.amend(slug, |meta| meta.topics.retain(|topic| topic != title))
    }

    fn titles(&self, slug: &str) -> Result<HashSet<String>> {
        Ok(self
            .topics(slug)?
            .into_iter()
            .map(|topic| topic.title)
            .collect())
    }

    pub fn write_topic(&self, slug: &str, title: &str, body: &str) -> Result<Topic> {
        let title = text::file(title);
        let path = path::topic(slug, &title);
        self.store.write(&path, body.as_bytes())?;
        self.amend(slug, |meta| {
            if !meta.topics.contains(&title) {
                meta.topics.push(title.clone());
            }
        })?;
        Ok(Topic {
            title,
            path,
            mtime: time::now(),
        })
    }
}
