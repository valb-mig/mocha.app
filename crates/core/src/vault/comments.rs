use crate::blend::comment::{Comment, Mark};
use crate::blend::device::Device;
use crate::{Error, Result, Vault, path, text, time};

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
        let mut resolved = None;
        self.edit(slug, version, id, |comments, at| {
            let found = &mut comments[at];
            found.resolved_at = Some(time::iso(time::now()));
            if !answer.trim().is_empty() {
                found.answer = Some(answer.trim().to_owned());
            }
            resolved = Some(found.clone());
        })?;
        resolved.ok_or_else(|| Error::new("comentário perdido"))
    }

    pub fn add_comment(
        &self,
        slug: &str,
        version: u32,
        (screen, device): (&str, Device),
        mark: Mark,
        said: &str,
    ) -> Result<Comment> {
        self.known(slug, version)?;
        let said = said.trim();
        if said.is_empty() {
            return Err(Error::new("comentário sem texto"));
        }
        let mut comments = self.comments(slug, version);
        let taken = comments.iter().map(|comment| comment.id.clone()).collect();
        let now = time::now();
        let comment = Comment {
            id: text::unique(&format!("c{:x}", now as u64), &taken, "-"),
            screen: screen.to_owned(),
            device,
            area: mark.area,
            text: said.to_owned(),
            target: Some(mark.target),
            created_at: time::iso(now),
            resolved_at: None,
            answer: None,
        };
        comments.push(comment.clone());
        self.save(&place(slug, version), &comments)?;
        self.touch(slug)?;
        Ok(comment)
    }

    pub fn reopen(&self, slug: &str, version: u32, id: &str) -> Result<()> {
        self.edit(slug, version, id, |comments, at| {
            comments[at].resolved_at = None;
            comments[at].answer = None;
        })
    }

    pub fn drop_comment(&self, slug: &str, version: u32, id: &str) -> Result<()> {
        self.edit(slug, version, id, |comments, at| drop(comments.remove(at)))
    }

    fn edit(
        &self,
        slug: &str,
        version: u32,
        id: &str,
        change: impl FnOnce(&mut Vec<Comment>, usize),
    ) -> Result<()> {
        self.known(slug, version)?;
        let mut comments = self.comments(slug, version);
        let missing = || Error(format!("comentário {id} não existe na v{version}"));
        let at = comments
            .iter()
            .position(|comment| comment.id == id)
            .ok_or_else(missing)?;
        change(&mut comments, at);
        self.save(&place(slug, version), &comments)?;
        self.touch(slug)
    }
}

pub(super) fn place(slug: &str, version: u32) -> String {
    path::join(&[&path::blend(slug, version), "comentarios.json"])
}
