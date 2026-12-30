use crate::board::{self, Folder, Note, Notes, Reference};
use crate::web::{Image, Web};
use crate::{Error, Result, Vault, path, text};

pub struct Added {
    pub reference: Reference,
    pub existed: bool,
}

impl Vault {
    pub fn folders(&self, slug: &str) -> Result<Vec<Folder>> {
        let mut names = self.folder_names(slug)?;
        names.retain(|name| !name.starts_with('.'));
        names.sort_by(|a, b| text::compare(a, b));
        let folder = |name: String| {
            let count = self.references(slug, &name)?.len();
            Ok(Folder {
                path: path::board(slug, &name),
                name,
                count,
            })
        };
        names.into_iter().map(folder).collect()
    }

    pub fn board(&self, slug: &str) -> Result<Vec<Reference>> {
        let mut all = self.references(slug, "")?;
        for folder in self.folders(slug)? {
            all.extend(self.references(slug, &folder.name)?);
        }
        Ok(all)
    }

    pub fn references(&self, slug: &str, folder: &str) -> Result<Vec<Reference>> {
        let dir = path::board(slug, folder);
        let mut notes = self.notes(slug, folder);
        let entries = self.store.list(&dir)?.into_iter();
        let images = entries.filter(|entry| !entry.dir && path::is_image(&entry.name));
        let mut found: Vec<Reference> = images
            .map(|entry| {
                let Note { note, link } = notes.remove(&entry.name).unwrap_or_default();
                Reference {
                    id: path::join(&[folder, &entry.name]),
                    path: path::join(&[&dir, &entry.name]),
                    folder: folder.to_owned(),
                    file: entry.name,
                    note: note.filter(|note| !note.is_empty()),
                    link,
                    mtime: entry.mtime,
                }
            })
            .collect();
        found.sort_by(|a, b| {
            b.mtime
                .total_cmp(&a.mtime)
                .then_with(|| text::compare(&a.file, &b.file))
        });
        Ok(found)
    }

    pub fn find_folder(&self, slug: &str, wanted: &str) -> Result<String> {
        let folders = self.folder_names(slug)?;
        if let Some(found) = matching(&folders, wanted) {
            return Ok(found.clone());
        }
        let known = if folders.is_empty() {
            "o quadro não tem pastas".to_owned()
        } else {
            format!("há: {}", folders.join(", "))
        };
        Err(Error(format!(
            "pasta de referências não encontrada: {wanted} ({known})"
        )))
    }

    pub fn add_reference(
        &self,
        slug: &str,
        web: &dyn Web,
        url: &str,
        folder: &str,
        given: Note,
    ) -> Result<Added> {
        let image = web.image(url, given.link.as_deref())?;
        self.add_image(slug, image, folder, given.note)
    }

    pub fn add_image(
        &self,
        slug: &str,
        image: Image,
        folder: &str,
        note: Option<String>,
    ) -> Result<Added> {
        let folder = self.make_folder(slug, folder)?;
        let (file, existed) = self.keep(slug, &folder, &image)?;
        let mut notes = self.notes(slug, &folder);
        let current = notes.remove(&file).unwrap_or_default();
        let clean = |text: Option<String>| {
            text.map(|text| text.trim().to_owned())
                .filter(|text| !text.is_empty())
        };
        let merged = Note {
            note: current.note.clone().or_else(|| clean(note)),
            link: current.link.clone().or_else(|| clean(image.link)),
        };
        if merged != current {
            notes.insert(file.clone(), merged);
            self.save_notes(slug, &folder, notes)?;
        }
        self.touch(slug)?;
        Ok(Added {
            reference: self.reference(slug, &folder, &file)?,
            existed,
        })
    }

    pub fn note_reference(&self, slug: &str, id: &str, note: &str) -> Result<()> {
        let (folder, file) = board::split(id)?;
        let mut notes = self.notes(slug, folder);
        let note = Some(note.trim().to_owned()).filter(|note| !note.is_empty());
        if notes.get(file).and_then(|known| known.note.clone()) == note {
            return Ok(());
        }
        notes.entry(file.to_owned()).or_default().note = note;
        self.save_notes(slug, folder, notes)?;
        self.touch(slug)
    }

    pub fn trash_reference(&self, slug: &str, id: &str) -> Result<()> {
        let (folder, file) = board::split(id)?;
        let from = path::join(&[&path::board(slug, folder), file]);
        self.store
            .rename(&from, &self.bin(slug, &["referencias", folder, file]))?;
        let mut notes = self.notes(slug, folder);
        if notes.remove(file).is_some() {
            self.save_notes(slug, folder, notes)?;
        }
        self.touch(slug)
    }

    pub fn new_folder(&self, slug: &str, name: &str) -> Result<String> {
        let taken = self.taken(&path::board(slug, ""))?;
        let name = text::unique(&text::file(name), &taken, " ");
        self.store.mkdir(&path::board(slug, &name))?;
        self.touch(slug)?;
        Ok(name)
    }

    pub fn rename_folder(&self, slug: &str, from: &str, to: &str) -> Result<String> {
        let from = self.find_folder(slug, from)?;
        let wanted = text::file(to);
        if wanted == from {
            return Ok(from);
        }
        let mut taken = self.taken(&path::board(slug, ""))?;
        taken.remove(&from);
        let name = text::unique(&wanted, &taken, " ");
        self.store
            .rename(&path::board(slug, &from), &path::board(slug, &name))?;
        self.touch(slug)?;
        Ok(name)
    }

    pub fn trash_folder(&self, slug: &str, name: &str) -> Result<()> {
        let name = self.find_folder(slug, name)?;
        self.store.rename(
            &path::board(slug, &name),
            &self.bin(slug, &["referencias", &name]),
        )?;
        self.touch(slug)
    }

    pub fn move_reference(&self, slug: &str, id: &str, to: &str) -> Result<Reference> {
        let (folder, file) = board::split(id)?;
        let target = self.make_folder(slug, to)?;
        if target == folder {
            return self.reference(slug, folder, file);
        }
        let dir = path::board(slug, &target);
        let name = text::unique_file(file, &self.taken(&dir)?);
        let from = path::join(&[&path::board(slug, folder), file]);
        self.store.rename(&from, &path::join(&[&dir, &name]))?;
        let mut left = self.notes(slug, folder);
        if let Some(note) = left.remove(file) {
            self.save_notes(slug, folder, left)?;
            let mut joined = self.notes(slug, &target);
            joined.insert(name.clone(), note);
            self.save_notes(slug, &target, joined)?;
        }
        self.touch(slug)?;
        self.reference(slug, &target, &name)
    }

    fn reference(&self, slug: &str, folder: &str, file: &str) -> Result<Reference> {
        let mut found = self.references(slug, folder)?.into_iter();
        let missing = || Error(format!("referência não encontrada: {file}"));
        found
            .find(|reference| reference.file == file)
            .ok_or_else(missing)
    }

    fn folder_names(&self, slug: &str) -> Result<Vec<String>> {
        let entries = self.store.list(&path::board(slug, ""))?.into_iter();
        Ok(entries
            .filter(|entry| entry.dir)
            .map(|entry| entry.name)
            .collect())
    }

    fn make_folder(&self, slug: &str, wanted: &str) -> Result<String> {
        if wanted.trim().is_empty() {
            return Ok(String::new());
        }
        if let Some(found) = matching(&self.folder_names(slug)?, wanted) {
            return Ok(found.clone());
        }
        let taken = self.taken(&path::board(slug, ""))?;
        let name = text::unique(&text::file(wanted), &taken, " ");
        self.store.mkdir(&path::board(slug, &name))?;
        Ok(name)
    }

    fn keep(&self, slug: &str, folder: &str, image: &Image) -> Result<(String, bool)> {
        let dir = path::board(slug, folder);
        let entries = self.store.list(&dir)?;
        let size = image.data.len() as u64;
        for entry in entries
            .iter()
            .filter(|entry| !entry.dir && entry.size == size)
        {
            if self.store.bytes(&path::join(&[&dir, &entry.name]))? == image.data {
                return Ok((entry.name.clone(), true));
            }
        }
        let name = self.lodge(&dir, &image.name, &image.data)?;
        Ok((name, false))
    }

    fn notes(&self, slug: &str, folder: &str) -> Notes {
        self.json(&notes_path(slug, folder)).unwrap_or_default()
    }

    fn save_notes(&self, slug: &str, folder: &str, mut notes: Notes) -> Result<()> {
        let told = |text: &Option<String>| text.as_ref().is_some_and(|text| !text.is_empty());
        notes.retain(|_, note| told(&note.note) || told(&note.link));
        let path = notes_path(slug, folder);
        if !notes.is_empty() {
            return self.save(&path, &notes);
        }
        if self.store.exists(&path) {
            self.store.remove(&path)
        } else {
            Ok(())
        }
    }
}

fn notes_path(slug: &str, folder: &str) -> String {
    path::join(&[&path::board(slug, folder), "referencias.json"])
}

fn matching<'f>(folders: &'f [String], wanted: &str) -> Option<&'f String> {
    let wanted = wanted.trim();
    let same = |name: &&String| text::fold(name) == text::fold(wanted);
    folders
        .iter()
        .find(|name| *name == wanted)
        .or_else(|| folders.iter().find(same))
}
