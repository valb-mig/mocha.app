use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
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
    events: Mutex<Receiver<Value>>,
    errors: Mutex<Vec<String>>,
}

#[derive(Clone, Copy)]
pub struct Clip {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
}

impl Page {
    pub fn open(pipe: Arc<Pipe>, url: &str, device: Device) -> Result<Self> {
        Self::prepared(pipe, url, device.size(), None)
    }

    pub fn prepared(
        pipe: Arc<Pipe>,
        url: &str,
        size: (u32, u32),
        script: Option<&str>,
    ) -> Result<Self> {
        let page = Self::blank(pipe, size)?;
        page.send("Page.enable", json!({}))?;
        page.send("Runtime.enable", json!({}))?;
        page.send("Runtime.addBinding", json!({ "name": "__mochaScroll" }))?;
        if let Some(source) = script {
            page.send(
                "Page.addScriptToEvaluateOnNewDocument",
                json!({ "source": source }),
            )?;
        }
        page.send("Page.navigate", json!({ "url": url }))?;
        page.loaded()?;
        page.evaluate("document.fonts.ready.then(() => true)")?;
        Ok(page)
    }

    pub fn blank(pipe: Arc<Pipe>, size: (u32, u32)) -> Result<Self> {
        let named = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        let made = pipe.send(None, "Target.createTarget", json!({ "url": "about:blank" }))?;
        let target = named(&made["targetId"]);
        let attach = json!({ "targetId": target, "flatten": true });
        let session = named(&pipe.send(None, "Target.attachToTarget", attach)?["sessionId"]);
        let events = Mutex::new(pipe.events(&session));
        let page = Self {
            pipe,
            target,
            session,
            size,
            events,
            errors: Mutex::default(),
        };
        page.resize(size)?;
        Ok(page)
    }

    pub fn resize(&self, (width, height): (u32, u32)) -> Result<()> {
        let size =
            json!({ "width": width, "height": height, "deviceScaleFactor": 1, "mobile": false });
        self.send("Emulation.setDeviceMetricsOverride", size)
            .map(drop)
    }

    pub fn cover(&self, width: u32) -> Result<Vec<u8>> {
        let (full, height) = self.size;
        let scale = f64::from(width) / f64::from(full);
        let clip = json!({ "x": 0, "y": 0, "width": full, "height": height, "scale": scale });
        self.jpeg(json!({ "clip": clip }))
    }

    pub fn jpeg(&self, mut params: Value) -> Result<Vec<u8>> {
        params["format"] = "jpeg".into();
        params["quality"] = 82.into();
        let jpeg = STANDARD.decode(self.capture(params)?);
        jpeg.map_err(|error| Error(error.to_string()))
    }

    pub fn shut(&self) {
        self.pipe.forget(&self.session);
        let _ = self.pipe.tell(
            None,
            "Target.closeTarget",
            json!({ "targetId": self.target }),
        );
    }

    pub fn fill(&self, html: &str) -> Result<()> {
        let tree = self.send("Page.getFrameTree", json!({}))?;
        let frame = &tree["frameTree"]["frame"]["id"];
        self.send(
            "Page.setDocumentContent",
            json!({ "frameId": frame, "html": html }),
        )?;
        self.evaluate("Promise.all([...document.images].map((image) => image.decode().catch(() => 0))).then(() => true)")?;
        Ok(())
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn clip(&self, clip: Clip) -> Result<String> {
        let Clip {
            x,
            y,
            width,
            height,
            scale,
        } = clip;
        let clip = json!({ "x": x, "y": y, "width": width, "height": height, "scale": scale });
        self.capture(json!({ "format": "png", "clip": clip }))
    }

    fn capture(&self, params: Value) -> Result<String> {
        match self.send("Page.captureScreenshot", params)?["data"].take() {
            Value::String(png) => Ok(png),
            _ => Err(Error::new("o Chrome não devolveu o print")),
        }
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
        let png = self.capture(params)?;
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

    pub fn recv(&self) -> Result<Value> {
        let event = held(&self.events)
            .recv()
            .map_err(|_| Error::new("a tela fechou"))?;
        self.note(&event);
        Ok(event)
    }

    pub fn wait(&self, method: &str, patience: Duration) -> Option<Value> {
        let events = held(&self.events);
        let until = Instant::now() + patience;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let event = events.recv_timeout(left).ok()?;
            self.note(&event);
            if event["method"] == method {
                return Some(event);
            }
        }
    }

    pub fn errors(&self) -> Vec<String> {
        held(&self.events)
            .try_iter()
            .for_each(|event| self.note(&event));
        held(&self.errors).clone()
    }

    fn note(&self, event: &Value) {
        let mut errors = held(&self.errors);
        if let Some(error) = failure(event).filter(|error| !errors.contains(error)) {
            errors.push(error);
        }
    }

    fn loaded(&self) -> Result<()> {
        let late = || {
            let seconds = PATIENCE.as_secs();
            Error(format!("a página não terminou de carregar em {seconds}s"))
        };
        self.wait("Page.loadEventFired", PATIENCE)
            .map(drop)
            .ok_or_else(late)
    }

    pub fn send(&self, method: &str, params: Value) -> Result<Value> {
        self.pipe.send(Some(&self.session), method, params)
    }

    pub fn tell(&self, method: &str, params: Value) -> Result<()> {
        self.pipe.tell(Some(&self.session), method, params)
    }

    pub fn evaluate(&self, expression: &str) -> Result<Value> {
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
        self.shut();
    }
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

fn failure(event: &Value) -> Option<String> {
    let params = &event["params"];
    let text = match event["method"].as_str()? {
        "Runtime.exceptionThrown" => {
            let thrown = &params["exceptionDetails"];
            thrown["exception"]["description"]
                .as_str()
                .or(thrown["text"].as_str())?
        }
        "Runtime.consoleAPICalled" if params["type"] == "error" => {
            let said = &params["args"][0];
            said["value"].as_str().or(said["description"].as_str())?
        }
        _ => return None,
    };
    text.lines().next().map(str::to_owned)
}
