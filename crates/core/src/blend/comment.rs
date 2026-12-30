use serde::{Deserialize, Serialize};
use serde_json::Number;

use super::device::Device;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Element {
    pub tag: String,
    #[serde(default)]
    pub classes: Vec<String>,
    #[serde(default)]
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Area {
    pub x: Number,
    pub y: Number,
    pub width: Number,
    pub height: Number,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Target {
    pub selector: String,
    #[serde(default)]
    pub text: String,
    pub elements: Vec<Element>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Mark {
    pub area: Area,
    pub target: Target,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    pub screen: String,
    pub device: Device,
    pub area: Area,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
}

impl Comment {
    pub fn open(&self) -> bool {
        self.resolved_at.is_none()
    }
}
