use serde::{Deserialize, Serialize};

use crate::text::pattern;

const SEP: &str = " · ";

pattern!(HEADING, r"^#+\s*");
pattern!(VERSION, r"^[vV][0-9]+\s*[:·–—-]?\s*");
pattern!(SENTENCE, r"[:.]\s");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Chosen,
    Discarded,
}

#[derive(Clone, Debug)]
pub struct Screen {
    pub file: String,
    pub title: String,
    pub group: String,
    pub label: String,
    pub status: Option<Status>,
    pub fresh: bool,
    pub stamp: u64,
}

pub struct Group<'s> {
    pub name: &'s str,
    pub screens: Vec<&'s Screen>,
}

pub fn place(title: &str, group: Option<&str>) -> (String, String) {
    if let Some(group) = group.filter(|group| !group.is_empty()) {
        let inside = title
            .strip_prefix(group)
            .and_then(|rest| rest.strip_prefix(SEP));
        return (group.to_owned(), inside.unwrap_or(title).to_owned());
    }
    match title.split_once(SEP) {
        Some((group, label)) if !group.is_empty() => (group.to_owned(), label.to_owned()),
        _ => (title.to_owned(), title.to_owned()),
    }
}

pub fn heading(notes: &str) -> Option<String> {
    let line = notes.lines().map(str::trim).find(|line| !line.is_empty())?;
    let bare = HEADING.replace(line, "");
    let text = VERSION.replace(&bare, "");
    let title = if line.starts_with('#') {
        &text
    } else {
        SENTENCE.split(&text).next().unwrap_or(&text)
    };
    let title: String = title.chars().take(80).collect();
    (!title.is_empty()).then_some(title)
}

pub fn groups<'s>(screens: impl Iterator<Item = &'s Screen>) -> Vec<Group<'s>> {
    let mut groups: Vec<Group> = Vec::new();
    for screen in screens {
        match groups.iter_mut().find(|group| group.name == screen.group) {
            Some(group) => group.screens.push(screen),
            None => groups.push(Group {
                name: &screen.group,
                screens: vec![screen],
            }),
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(group: &str, label: &str) -> (String, String) {
        (group.into(), label.into())
    }

    #[test]
    fn group_comes_from_the_title_or_the_mark() {
        assert_eq!(place("Fila · A · Lista", None), pair("Fila", "A · Lista"));
        assert_eq!(place("Início", None), pair("Início", "Início"));
        assert_eq!(place("Fila · Lista", Some("Fila")), pair("Fila", "Lista"));
        assert_eq!(
            place("Fila · Lista", Some("Outra")),
            pair("Outra", "Fila · Lista")
        );
    }

    #[test]
    fn first_line_of_the_notes_names_the_version() {
        assert_eq!(
            heading("\n# v42 · Biblioteca\ntexto").as_deref(),
            Some("Biblioteca")
        );
        assert_eq!(
            heading("Uma barra só. O resto fica").as_deref(),
            Some("Uma barra só")
        );
        assert_eq!(heading("  \n"), None);
    }
}
