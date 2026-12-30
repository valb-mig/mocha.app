use std::cmp::Ordering;

use crate::blend::icon::Icon;
use crate::blend::tokens::Tokens;
use crate::blend::usage::{self, Usage};
use crate::blend::{Blend, Mark, Meta, Screen, Status, component, part, pieces, screen, starter};
use crate::store::Entry;
use crate::{Error, Result, Vault, path, text, time};

use super::comments;

pub(super) const COMPONENTS: &str = "componentes";
pub(super) const PARTS: &str = "partes";
const ICONS: &str = "icones";
const INDEX: &str = "index.html";
const META: &str = "blend.json";
const NOTES: &str = "notas.md";
const TOKENS: &str = "tokens.json";
const TOKENS_CSS: &str = "tokens.css";
const SHEET: &str = "componentes.css";
const SCRIPT: &str = "partes.js";
const BUILT: [(&str, &str); 4] = [
    (TOKENS_CSS, TOKENS),
    (SHEET, "componentes/*.html"),
    (SCRIPT, "partes/*.html"),
    (
        pieces::FILE,
        "o HTML com os atributos data-*, que o mocha cuida dele",
    ),
];
const HEAD: usize = 4000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Origin {
    #[default]
    Newest,
    Version(u32),
    Starter {
        kit: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cover {
    pub version: u32,
    pub file: String,
    pub stamp: u64,
}

pub struct Change {
    pub file: String,
    pub group: Option<String>,
    pub status: Option<Option<Status>>,
}

pub(super) fn inside(slug: &str, version: u32, rest: &str) -> String {
    path::join(&[&path::blend(slug, version), rest])
}

impl Vault {
    pub fn blends(&self, slug: &str) -> Result<Vec<Blend>> {
        self.versions(slug)?
            .into_iter()
            .map(|version| self.blend(slug, version))
            .collect()
    }

    pub fn pick(&self, slug: &str, version: Option<u32>) -> Result<u32> {
        if let Some(version) = version {
            return self.known(slug, version).map(|()| version);
        }
        let none = || Error::new("esta ideia ainda não tem blend. Use criar_blend.");
        self.versions(slug)?.first().copied().ok_or_else(none)
    }

    pub fn blend(&self, slug: &str, version: u32) -> Result<Blend> {
        self.known(slug, version)?;
        let dir = path::blend(slug, version);
        let entries = self.store.list(&dir)?;
        let meta = self.blend_meta(slug, version, &entries);
        let created = time::parse(&meta.created_at);
        let styled = styled(&entries);
        let pages = entries
            .iter()
            .filter(|entry| !entry.dir && path::ext(&entry.name) == "html");
        let mut screens: Vec<Screen> = pages
            .map(|entry| {
                let mark = meta.screens.get(&entry.name).cloned().unwrap_or_default();
                let title = self.title(&dir, &entry.name);
                let (group, label) = screen::place(&title, mark.group.as_deref());
                let newer = created.is_some_and(|created| entry.mtime.floor() > created);
                Screen {
                    file: entry.name.clone(),
                    title,
                    group,
                    label,
                    status: mark.status,
                    fresh: meta.based_on.is_some() && newer,
                    stamp: styled.max(entry.mtime as u64),
                }
            })
            .collect();
        screens.sort_by(|a, b| order(&a.file, &b.file));
        Ok(Blend {
            version,
            title: screen::heading(&self.blend_notes(slug, version)),
            path: dir,
            created: meta.created_at,
            based: meta.based_on,
            screens,
        })
    }

    pub fn heads(&self, slug: &str) -> Result<Vec<(u32, Option<String>)>> {
        let versions = self.versions(slug)?.into_iter();
        let named = |version| (version, screen::heading(&self.blend_notes(slug, version)));
        Ok(versions.map(named).collect())
    }

    pub fn cover(&self, slug: &str) -> Option<Cover> {
        let version = *self.versions(slug).ok()?.first()?;
        let entries = self.store.list(&path::blend(slug, version)).ok()?;
        let meta = self.blend_meta(slug, version, &entries);
        let live = |entry: &&Entry| {
            let mark = meta.screens.get(&entry.name);
            path::ext(&entry.name) == "html"
                && mark.is_none_or(|mark| mark.status != Some(Status::Discarded))
        };
        let pages = entries.iter().filter(live);
        let first = pages.min_by(|a, b| order(&a.name, &b.name))?;
        let stamp = styled(&entries).max(first.mtime as u64);
        Some(Cover {
            version,
            file: first.name.clone(),
            stamp,
        })
    }

    pub fn usage(&self, slug: &str, version: u32, file: &str) -> Result<Usage> {
        let html = self.read(slug, version, file)?;
        let components = self.components(slug, version)?;
        Ok(usage::read(
            &html,
            &components,
            &self.tokens(slug, version)?,
        ))
    }

    pub fn create_blend(&self, slug: &str, from: Origin, notes: &str) -> Result<Blend> {
        let versions = self.versions(slug)?;
        let newest = versions.first().copied();
        let next = newest.unwrap_or(0) + 1;
        let source = match from {
            Origin::Newest => newest,
            Origin::Version(version) => Some(version),
            Origin::Starter { .. } => None,
        };
        let mut meta = Meta {
            based_on: source,
            ..Meta::default()
        };
        match source {
            Some(version) => {
                self.known(slug, version)?;
                meta.screens = self.carry(slug, version, next)?;
            }
            None => self.start(slug, next, from != Origin::Starter { kit: false })?,
        }
        meta.created_at = time::iso(time::now());
        self.save(&inside(slug, next, META), &meta)?;
        self.store
            .write(&inside(slug, next, NOTES), notes.as_bytes())?;
        self.touch(slug)?;
        self.blend(slug, next)
    }

    pub fn organize(&self, slug: &str, version: u32, changes: Vec<Change>) -> Result<Blend> {
        let blend = self.blend(slug, version)?;
        let missing = |change: &&Change| !blend.screens.iter().any(|s| s.file == change.file);
        if let Some(change) = changes.iter().find(missing) {
            return Err(Error(format!("v{version} não tem {}", change.file)));
        }
        let entries = self.store.list(&blend.path)?;
        let mut meta = self.blend_meta(slug, version, &entries);
        for change in changes {
            let mark = meta.screens.entry(change.file).or_default();
            if let Some(group) = change.group {
                mark.group = Some(group.trim().to_owned()).filter(|group| !group.is_empty());
            }
            if let Some(status) = change.status {
                mark.status = status;
            }
        }
        meta.screens
            .retain(|_, mark| mark.group.is_some() || mark.status.is_some());
        self.save(&inside(slug, version, META), &meta)?;
        self.blend(slug, version)
    }

    pub fn read(&self, slug: &str, version: u32, file: &str) -> Result<String> {
        self.store
            .read(&path::within(&path::blend(slug, version), file)?)
    }

    pub fn write(&self, slug: &str, version: u32, file: &str, body: &str) -> Result<String> {
        self.known(slug, version)?;
        let dir = path::blend(slug, version);
        let path = path::within(&dir, file)?;
        let file = path[dir.len() + 1..].to_owned();
        if let Some((built, source)) = BUILT.iter().find(|(built, _)| *built == file) {
            return Err(Error(format!("{built} é gerado: escreva {source}")));
        }
        if file == TOKENS {
            self.write_tokens(slug, version, serde_json::from_str(body)?)?;
            return Ok(file);
        }
        self.store.write(&path, body.as_bytes())?;
        match (file.split('/').next(), path::ext(&file).as_str()) {
            (Some(COMPONENTS), "html") => self.build_components(slug, version)?,
            (Some(PARTS), "html") => self.build_parts(slug, version)?,
            (Some(ICONS), "svg") => self.build_tokens(slug, version)?,
            _ => {}
        }
        if path::ext(&file) == "html" && pieces::loaded(body) {
            self.build_pieces(slug, version)?;
        }
        Ok(file)
    }

    pub fn attach(&self, slug: &str, version: u32, file: &str, data: &[u8]) -> Result<String> {
        self.known(slug, version)?;
        let path = path::within(&inside(slug, version, "assets"), file)?;
        self.store.write(&path, data)?;
        Ok(path)
    }

    pub fn build(&self, slug: &str, version: u32) -> Result<()> {
        self.build_components(slug, version)?;
        self.build_parts(slug, version)?;
        let mut pages = self.pages(&path::blend(slug, version), "html")?;
        pages.extend(self.pages(&inside(slug, version, COMPONENTS), "html")?);
        pages.extend(self.pages(&inside(slug, version, PARTS), "html")?);
        if pages.iter().any(|page| pieces::loaded(&page.text)) {
            self.build_pieces(slug, version)?;
        }
        if self.store.exists(&inside(slug, version, TOKENS)) {
            self.build_tokens(slug, version)?;
        }
        Ok(())
    }

    pub fn blend_notes(&self, slug: &str, version: u32) -> String {
        self.store
            .read(&inside(slug, version, NOTES))
            .unwrap_or_default()
    }

    pub fn tokens(&self, slug: &str, version: u32) -> Result<Tokens> {
        let path = inside(slug, version, TOKENS);
        if !self.store.exists(&path) {
            return Ok(Tokens::default());
        }
        let read = serde_json::from_str::<Tokens>(&self.store.read(&path)?);
        read.map_err(|error| Error(format!("tokens.json inválido: {error}")))?
            .check()
    }

    pub fn write_tokens(&self, slug: &str, version: u32, tokens: Tokens) -> Result<Tokens> {
        let tokens = tokens.check()?;
        self.save(&inside(slug, version, TOKENS), &tokens)?;
        self.build_tokens(slug, version)?;
        Ok(tokens)
    }

    pub fn icons(&self, slug: &str, version: u32) -> Result<Vec<Icon>> {
        let dir = inside(slug, version, ICONS);
        let pages = self.pages(&dir, "svg")?.into_iter();
        let mut icons: Vec<Icon> = pages
            .map(|page| Icon {
                name: path::split(&page.name).0.to_owned(),
                path: path::join(&[&dir, &page.name]),
                file: page.name,
                svg: page.text,
            })
            .collect();
        icons.sort_by(|a, b| text::compare(&a.name, &b.name));
        Ok(icons)
    }

    pub fn add_icon(&self, slug: &str, version: u32, name: &str, svg: String) -> Result<Icon> {
        self.known(slug, version)?;
        let name = text::slug(name).unwrap_or_else(|| "icone".into());
        let file = format!("{name}.svg");
        let path = path::join(&[&inside(slug, version, ICONS), &file]);
        self.store.write(&path, svg.as_bytes())?;
        self.build_tokens(slug, version)?;
        Ok(Icon {
            name,
            file,
            path,
            svg,
        })
    }

    pub fn files(&self, slug: &str, version: u32) -> Result<Vec<String>> {
        let dir = path::blend(slug, version);
        let (mut files, mut pending) = (Vec::new(), vec![String::new()]);
        while let Some(inner) = pending.pop() {
            for entry in self.store.list(&path::join(&[&dir, &inner]))? {
                let file = path::join(&[&inner, &entry.name]);
                if entry.dir {
                    pending.push(file)
                } else {
                    files.push(file)
                }
            }
        }
        files.sort_by(|a, b| text::compare(a, b));
        Ok(files)
    }

    pub(super) fn known(&self, slug: &str, version: u32) -> Result<()> {
        if self.store.exists(&path::blend(slug, version)) {
            return Ok(());
        }
        Err(Error(format!("a versão v{version} não existe")))
    }

    fn start(&self, slug: &str, version: u32, kit: bool) -> Result<()> {
        let meta = self.meta(slug)?;
        for (file, html) in starter::files(meta.kind, &meta.name, kit) {
            self.store
                .write(&inside(slug, version, file), html.as_bytes())?;
        }
        self.write_tokens(slug, version, starter::tokens()?)?;
        self.build(slug, version)
    }

    fn carry(
        &self,
        slug: &str,
        from: u32,
        to: u32,
    ) -> Result<std::collections::BTreeMap<String, Mark>> {
        let dir = path::blend(slug, to);
        self.store.copy(&path::blend(slug, from), &dir)?;
        self.store.remove(&comments::place(slug, to))?;
        let entries = self.store.list(&path::blend(slug, from))?;
        let mut screens = self.blend_meta(slug, from, &entries).screens;
        for (file, _) in screens
            .iter()
            .filter(|(_, mark)| mark.status == Some(Status::Discarded))
        {
            self.store.remove(&path::within(&dir, file)?)?;
        }
        screens.retain(|_, mark| mark.status != Some(Status::Discarded));
        Ok(screens)
    }

    fn blend_meta(&self, slug: &str, version: u32, entries: &[Entry]) -> Meta {
        self.json(&inside(slug, version, META)).unwrap_or_else(|| {
            let oldest = entries
                .iter()
                .map(|entry| entry.mtime)
                .fold(time::now(), f64::min);
            Meta {
                created_at: time::iso(oldest),
                ..Meta::default()
            }
        })
    }

    fn title(&self, dir: &str, file: &str) -> String {
        let html = self
            .store
            .read(&path::join(&[dir, file]))
            .unwrap_or_default();
        let head = html
            .char_indices()
            .nth(HEAD)
            .map_or(html.len(), |(at, _)| at);
        let named = component::title(&html[..head]);
        named.unwrap_or_else(|| path::split(file).0.to_owned())
    }

    fn build_tokens(&self, slug: &str, version: u32) -> Result<()> {
        let css = self.tokens(slug, version)?.css(&self.icons(slug, version)?);
        self.refresh(&inside(slug, version, TOKENS_CSS), &css)
    }

    fn build_components(&self, slug: &str, version: u32) -> Result<()> {
        let components = self.components(slug, version)?;
        let path = inside(slug, version, SHEET);
        if components.is_empty() && !self.store.exists(&path) {
            return Ok(());
        }
        self.refresh(&path, &component::sheet(&components))
    }

    fn build_pieces(&self, slug: &str, version: u32) -> Result<()> {
        self.refresh(&inside(slug, version, pieces::FILE), &pieces::script())
    }

    fn build_parts(&self, slug: &str, version: u32) -> Result<()> {
        let parts = self.parts(slug, version)?;
        let path = inside(slug, version, SCRIPT);
        if parts.is_empty() && !self.store.exists(&path) {
            return Ok(());
        }
        self.refresh(&path, &part::script(&parts)?)
    }
}

fn order(a: &str, b: &str) -> Ordering {
    (b == INDEX)
        .cmp(&(a == INDEX))
        .then_with(|| text::compare(a, b))
}

fn styled(entries: &[Entry]) -> u64 {
    let shared = [TOKENS_CSS, SHEET, SCRIPT];
    let sheets = entries
        .iter()
        .filter(|entry| shared.contains(&entry.name.as_str()));
    sheets.map(|entry| entry.mtime as u64).max().unwrap_or(0)
}
