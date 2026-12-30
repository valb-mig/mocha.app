use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use mocha_core::blend::device::Device;
use mocha_core::{Error, Result};
use serde_json::{Value, json};

use super::pipe::Pipe;

const PATIENCE: Duration = Duration::from_secs(20);
const TALLEST: u32 = 4000;
const PROBE: &str = include_str!("probe.js");

pub struct Shot {
    pub png: String,
    pub width: u32,
    pub height: u32,
    pub cut: bool,
}

pub struct Page {
    pipe: Arc<Pipe>,
    target: String,
    session: String,
    size: (u32, u32),
}

impl Page {
    pub fn open(pipe: Arc<Pipe>, url: &str, device: Device) -> Result<Self> {
        let named = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        let made = pipe.send(None, "Target.createTarget", json!({ "url": "about:blank" }))?;
        let target = named(&made["targetId"]);
        let attach = json!({ "targetId": target, "flatten": true });
        let session = named(&pipe.send(None, "Target.attachToTarget", attach)?["sessionId"]);
        let events = pipe.events(&session);
        let page = Self {
            pipe,
            target,
            session,
            size: device.size(),
        };
        let (width, height) = page.size;
        page.send(
            "Emulation.setDeviceMetricsOverride",
            json!({ "width": width, "height": height, "deviceScaleFactor": 1, "mobile": false }),
        )?;
        page.send("Page.enable", json!({}))?;
        page.send("Page.navigate", json!({ "url": url }))?;
        loaded(&events)?;
        page.pipe.forget(&page.session);
        page.evaluate("document.fonts.ready.then(() => true)")?;
        Ok(page)
    }

    pub fn shot(&self, full: bool) -> Result<Shot> {
        let (width, fold) = self.size;
        let content = if full {
            let tall = self.evaluate("document.documentElement.scrollHeight")?;
            tall.as_u64()
                .and_then(|tall| u32::try_from(tall).ok())
                .unwrap_or(fold)
        } else {
            fold
        };
        let height = content.max(fold).min(TALLEST);
        let clip = json!({ "x": 0, "y": 0, "width": width, "height": height, "scale": 1 });
        let params = json!({ "format": "png", "captureBeyondViewport": full, "clip": clip });
        let png = match self.send("Page.captureScreenshot", params)?["data"].take() {
            Value::String(png) => png,
            _ => return Err(Error::new("o Chrome não devolveu o print")),
        };
        Ok(Shot {
            png,
            width,
            height,
            cut: content > height,
        })
    }

    pub fn inspect(&self) -> Result<Value> {
        self.evaluate(&format!("({PROBE})({})", self.size.0))
    }

    pub fn events(&self) -> Receiver<Value> {
        self.pipe.events(&self.session)
    }

    pub fn send(&self, method: &str, params: Value) -> Result<Value> {
        self.pipe.send(Some(&self.session), method, params)
    }

    pub fn tell(&self, method: &str, params: Value) -> Result<()> {
        self.pipe.tell(Some(&self.session), method, params)
    }

    fn evaluate(&self, expression: &str) -> Result<Value> {
        let params =
            json!({ "expression": expression, "awaitPromise": true, "returnByValue": true });
        let mut reply = self.send("Runtime.evaluate", params)?;
        if let Some(failed) = reply.get("exceptionDetails") {
            let told = failed["exception"]["description"]
                .as_str()
                .or(failed["text"].as_str());
            return Err(Error::new(told.unwrap_or("a página falhou")));
        }
        Ok(reply["result"]["value"].take())
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        self.pipe.forget(&self.session);
        let _ = self.pipe.send(
            None,
            "Target.closeTarget",
            json!({ "targetId": self.target }),
        );
    }
}

fn loaded(events: &Receiver<Value>) -> Result<()> {
    let until = Instant::now() + PATIENCE;
    loop {
        let left = until.saturating_duration_since(Instant::now());
        let late = |_| {
            Error(format!(
                "a página não terminou de carregar em {}s",
                PATIENCE.as_secs()
            ))
        };
        if events.recv_timeout(left).map_err(late)?["method"] == "Page.loadEventFired" {
            return Ok(());
        }
    }
}
