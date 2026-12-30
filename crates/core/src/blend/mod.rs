pub mod check;
pub mod color;
pub mod comment;
pub mod component;
mod css;
pub mod device;
pub mod drawing;
pub mod icon;
pub mod part;
pub mod pieces;
pub mod screen;
pub mod starter;
pub mod tokens;
pub mod usage;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use screen::{Screen, Status};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mark {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub based_on: Option<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub screens: BTreeMap<String, Mark>,
}

#[derive(Clone, Debug)]
pub struct Blend {
    pub version: u32,
    pub title: Option<String>,
    pub path: String,
    pub created: String,
    pub based: Option<u32>,
    pub screens: Vec<Screen>,
}

impl Blend {
    pub fn live(&self) -> impl Iterator<Item = &Screen> {
        let kept = |screen: &&Screen| screen.status != Some(Status::Discarded);
        self.screens.iter().filter(kept)
    }

    pub fn discarded(&self) -> impl Iterator<Item = &Screen> {
        let gone = |screen: &&Screen| screen.status == Some(Status::Discarded);
        self.screens.iter().filter(gone)
    }
}
