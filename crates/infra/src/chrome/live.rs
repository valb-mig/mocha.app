use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mocha_core::{Error, Result};
use serde_json::{Value, json};

use super::Chrome;
use super::act;
use super::page::Page;
use super::pipe::Pipe;

const QUALITY: u8 = 85;
const FINISHED: &str = "Promise.race([
  new Promise((done) => setTimeout(done, 15000)),
  new Promise((done) => setTimeout(done, 300)).then(() =>
    Promise.allSettled(document.getAnimations()
      .filter((one) => one.playState === 'running' && one.effect.getComputedTiming().endTime !== Infinity)
      .map((one) => one.finished))),
]).then(() => true)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Down,
    Up,
}

pub struct Live {
    chrome: Chrome,
    page: Arc<Page>,
}

pub struct Frames {
    page: Arc<Page>,
}

impl Live {
    pub(super) fn open(
        chrome: Chrome,
        pipe: Arc<Pipe>,
        url: &str,
        size: (u32, u32),
    ) -> Result<(Self, Frames)> {
        let page = Arc::new(Page::prepared(pipe, url, size, None)?);
        let live = Self {
            chrome,
            page: page.clone(),
        };
        live.resume()?;
        Ok((live, Frames { page }))
    }

    pub fn resume(&self) -> Result<()> {
        self.page
            .tell("Page.setWebLifecycleState", json!({ "state": "active" }))?;
        self.page.tell(
            "Page.startScreencast",
            json!({ "format": "jpeg", "quality": QUALITY }),
        )
    }

    pub fn pause(&self) -> Result<()> {
        self.page.tell("Page.stopScreencast", json!({}))?;
        self.page
            .tell("Page.setWebLifecycleState", json!({ "state": "frozen" }))
    }

    pub fn finish(&self) -> Result<()> {
        self.page.evaluate(FINISHED).map(drop)
    }

    pub fn resize(&self, size: (u32, u32)) -> Result<()> {
        self.page.resize(size)
    }

    pub fn key(&self, name: &str) -> Result<()> {
        let mut strokes = act::strokes(name).into_iter().flatten();
        strokes.try_for_each(|stroke| self.page.tell("Input.dispatchKeyEvent", stroke))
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
        self.chrome.touch();
        self.page.tell("Input.dispatchMouseEvent", params)
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.page.shut();
    }
}

impl Frames {
    pub fn next(&self) -> Result<Vec<u8>> {
        loop {
            let event = self.page.recv()?;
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
