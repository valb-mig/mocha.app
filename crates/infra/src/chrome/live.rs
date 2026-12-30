use std::sync::Arc;
use std::sync::mpsc::Receiver;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mocha_core::blend::device::Device;
use mocha_core::{Error, Result};
use serde_json::{Value, json};

use super::page::Page;
use super::pipe::Pipe;

const QUALITY: u8 = 85;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Down,
    Up,
}

pub struct Live {
    page: Arc<Page>,
}

pub struct Frames {
    page: Arc<Page>,
    events: Receiver<Value>,
}

impl Live {
    pub(super) fn open(pipe: Arc<Pipe>, url: &str, device: Device) -> Result<(Self, Frames)> {
        let page = Arc::new(Page::open(pipe, url, device)?);
        let events = page.events();
        page.send(
            "Page.startScreencast",
            json!({ "format": "jpeg", "quality": QUALITY }),
        )?;
        Ok((Self { page: page.clone() }, Frames { page, events }))
    }

    pub fn hover(&self, x: f64, y: f64) -> Result<()> {
        self.mouse(json!({ "type": "mouseMoved", "x": x, "y": y }))
    }

    pub fn click(&self, press: Press, x: f64, y: f64) -> Result<()> {
        let kind = if press == Press::Down {
            "mousePressed"
        } else {
            "mouseReleased"
        };
        self.mouse(json!({ "type": kind, "x": x, "y": y, "button": "left", "clickCount": 1 }))
    }

    pub fn scroll(&self, x: f64, y: f64, across: f64, down: f64) -> Result<()> {
        self.mouse(
            json!({ "type": "mouseWheel", "x": x, "y": y, "deltaX": across, "deltaY": down }),
        )
    }

    pub fn write(&self, text: &str) -> Result<()> {
        self.page.tell("Input.insertText", json!({ "text": text }))
    }

    pub fn reload(&self) -> Result<()> {
        self.page.tell("Page.reload", json!({}))
    }

    fn mouse(&self, params: Value) -> Result<()> {
        self.page.tell("Input.dispatchMouseEvent", params)
    }
}

impl Frames {
    pub fn next(&self) -> Result<Vec<u8>> {
        loop {
            let event = self
                .events
                .recv()
                .map_err(|_| Error::new("a tela fechou"))?;
            if event["method"] != "Page.screencastFrame" {
                continue;
            }
            let params = &event["params"];
            let seen = json!({ "sessionId": params["sessionId"] });
            self.page.tell("Page.screencastFrameAck", seen)?;
            let data = params["data"].as_str().unwrap_or_default();
            return STANDARD
                .decode(data)
                .map_err(|error| Error(error.to_string()));
        }
    }
}
