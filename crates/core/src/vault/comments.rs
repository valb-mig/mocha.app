use crate::blend::comment::Comment;
use crate::{Error, Result, Vault, path, time};

impl Vault {
    pub fn comments(&self, slug: &str, version: u32) -> Vec<Comment> {
        self.json(&place(slug, version)).unwrap_or_default()
    }

    pub fn open_comments(&self, slug: &str) -> Result<usize> {
        let versions = self.versions(slug)?.into_iter();
        let open = versions
            .flat_map(|version| self.comments(slug, version))
            .filter(Comment::open);
        Ok(open.count())
    }

    pub fn resolve(&self, slug: &str, version: u32, id: &str, answer: &str) -> Result<Comment> {
        self.known(slug, version)?;
        let mut comments = self.comments(slug, version);
        let missing = || Error(format!("comentário {id} não existe na v{version}"));
        let found = comments
            .iter_mut()
            .find(|comment| comment.id == id)
            .ok_or_else(missing)?;
        found.resolved_at = Some(time::iso(time::now()));
        if !answer.trim().is_empty() {
            found.answer = Some(answer.trim().to_owned());
        }
        let resolved = found.clone();
        self.save(&place(slug, version), &comments)?;
        self.touch(slug)?;
        Ok(resolved)
    }
}

pub(super) fn place(slug: &str, version: u32) -> String {
    path::join(&[&path::blend(slug, version), "comentarios.json"])
}
