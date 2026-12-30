use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    App,
    Piece,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    pub name: String,
    #[serde(default)]
    pub kind: Kind,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub topics: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Idea {
    pub slug: String,
    pub name: String,
    pub kind: Kind,
    pub created: String,
    pub updated: String,
    pub topics: usize,
    pub versions: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Topic {
    pub title: String,
    pub path: String,
    pub mtime: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Match {
    pub slug: String,
    pub name: String,
    pub score: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit: Option<String>,
}
