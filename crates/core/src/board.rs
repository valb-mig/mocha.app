use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

pub type Notes = BTreeMap<String, Note>;

#[derive(Clone, Debug)]
pub struct Reference {
    pub id: String,
    pub file: String,
    pub folder: String,
    pub path: String,
    pub note: Option<String>,
    pub link: Option<String>,
    pub mtime: f64,
}

#[derive(Clone, Debug)]
pub struct Folder {
    pub name: String,
    pub path: String,
    pub count: usize,
}

pub fn split(id: &str) -> Result<(&str, &str)> {
    let (folder, file) = id.rsplit_once('/').unwrap_or(("", id));
    let bad = |part: &str| matches!(part, "." | "..") || part.contains(['\\', '/']);
    if file.is_empty() || bad(folder) || bad(file) {
        return Err(Error(format!("referência inválida: {id}")));
    }
    Ok((folder, file))
}
