use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mocha_core::blend::comment::{Area, Mark};
use mocha_core::{Error, Result};
use serde_json::{Value, json};

use super::Chrome;
use super::act;
use super::page::Page;
use super::pipe::Pipe;

const QUALITY: u8 = 85;
const REVIEW: &str = include_str!("review.js");
const FINISHED: &str = "Promise.race([
  new Promise((done) => setTimeout(done, 15000)),
  new Promise((done) => setTimeout(done, 500)).then(() =>
    Promise.allSettled(document.getAnimations()
      .filter((one) => one.playState === 'running' && one.effect.getComputedTiming().endTime !== Infinity)
      .map((one) => one.finished))),
]).then(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(true)))))";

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
        let page = Arc::new(Page::prepared(pipe, url, size, Some(REVIEW))?);
        let live = Self {
            chrome,
            page: page.clone(),
        };
        live.resume()?;
        Ok((live, Frames { page }))
    }

    pub fn resume(&self) -> Result<()> {
        self.run("window.__mochaReview?.wake()")?;
        let cast = json!({ "format": "jpeg", "quality": QUALITY });
        self.page.tell("Page.startScreencast", cast)
    }

    pub fn pause(&self) -> Result<Vec<u8>> {
        self.run("window.__mochaReview?.rest()")?;
        self.page.tell("Page.stopScreencast", json!({}))?;
        self.page.jpeg(json!({}))
    }

    fn run(&self, script: &str) -> Result<()> {
        self.page
            .tell("Runtime.evaluate", json!({ "expression": script }))
    }

    pub fn measure(&self, x: f64, y: f64, width: f64, height: f64) -> Result<Mark> {
        let script = format!("window.__mochaReview.measure({x}, {y}, {width}, {height})");
        Ok(serde_json::from_value(self.page.evaluate(&script)?)?)
    }

    pub fn reveal(&self, area: &Area) -> Result<()> {
        if area.fixed == Some(true) {
            return Ok(());
        }
        let Area { x, y, height, .. } = area;
        let script = format!("window.__mochaReview.reveal({x}, {y}, {height})");
        self.page.evaluate(&script).map(drop)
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

pub enum Beat {
    Frame(Vec<u8>),
    Scroll(f64, f64),
}

impl Frames {
    pub fn next(&self) -> Result<Beat> {
        loop {
            let event = self.page.recv()?;
            let params = &event["params"];
            match event["method"].as_str() {
                Some("Page.screencastFrame") => {
                    let seen = json!({ "sessionId": params["sessionId"] });
                    self.page.tell("Page.screencastFrameAck", seen)?;
                    let data = STANDARD.decode(params["data"].as_str().unwrap_or_default());
                    return data
                        .map(Beat::Frame)
                        .map_err(|error| Error(error.to_string()));
                }
                Some("Runtime.bindingCalled") => {
                    let told = params["payload"].as_str().unwrap_or_default();
                    let told: Value = serde_json::from_str(told).unwrap_or_default();
                    if let (Some(x), Some(y)) = (told["x"].as_f64(), told["y"].as_f64()) {
                        return Ok(Beat::Scroll(x, y));
                    }
                }
                _ => {}
            }
        }
    }
}
