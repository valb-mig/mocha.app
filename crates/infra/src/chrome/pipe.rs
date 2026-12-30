use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, PipeReader, PipeWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use mocha_core::{Error, Result};
use serde_json::{Value, json};

use crate::os;

const PATIENCE: Duration = Duration::from_secs(20);
const GRACE: Duration = Duration::from_secs(2);
const STEP: Duration = Duration::from_millis(20);

type Reply = std::result::Result<Value, String>;

#[derive(Default)]
struct Desk {
    last: u64,
    gone: bool,
    waiting: HashMap<u64, Sender<Reply>>,
    events: HashMap<String, Sender<Value>>,
}

pub struct Pipe {
    writer: Mutex<Option<PipeWriter>>,
    child: Mutex<Child>,
    profile: PathBuf,
    desk: Arc<Mutex<Desk>>,
}

fn held<T>(lock: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

fn gone() -> Error {
    Error::new("o Chrome fechou")
}

impl Pipe {
    pub fn open(browser: &Path, flags: &[&str]) -> Result<Self> {
        let profile = super::profile()?;
        let mut args = vec![format!("--user-data-dir={}", profile.display())];
        args.extend(flags.iter().map(|flag| (*flag).to_owned()));
        let failed = |error| Error(format!("não consegui abrir {}: {error}", browser.display()));
        let (child, reader, writer) = os::launch(browser, &args, &profile).map_err(failed)?;
        let desk = Arc::new(Mutex::new(Desk::default()));
        let heard = desk.clone();
        thread::spawn(move || listen(reader, &heard));
        Ok(Self {
            writer: Mutex::new(Some(writer)),
            child: Mutex::new(child),
            profile,
            desk,
        })
    }

    pub fn alive(&self) -> bool {
        !held(&self.desk).gone
    }

    pub fn send(&self, session: Option<&str>, method: &str, params: Value) -> Result<Value> {
        let (tell, reply) = mpsc::channel();
        let id = self.next(Some(tell))?;
        self.write(id, session, method, params)?;
        match reply.recv_timeout(PATIENCE) {
            Ok(reply) => reply.map_err(Error),
            Err(RecvTimeoutError::Disconnected) => Err(gone()),
            Err(RecvTimeoutError::Timeout) => {
                held(&self.desk).waiting.remove(&id);
                Err(Error(format!("o Chrome não respondeu a {method}")))
            }
        }
    }

    pub fn tell(&self, session: Option<&str>, method: &str, params: Value) -> Result<()> {
        let id = self.next(None)?;
        self.write(id, session, method, params)
    }

    fn next(&self, waiting: Option<Sender<Reply>>) -> Result<u64> {
        let mut desk = held(&self.desk);
        if desk.gone {
            return Err(gone());
        }
        desk.last += 1;
        let id = desk.last;
        if let Some(waiting) = waiting {
            desk.waiting.insert(id, waiting);
        }
        Ok(id)
    }

    fn write(&self, id: u64, session: Option<&str>, method: &str, params: Value) -> Result<()> {
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session {
            message["sessionId"] = session.into();
        }
        let mut line = message.to_string().into_bytes();
        line.push(0);
        let mut writer = held(&self.writer);
        writer
            .as_mut()
            .ok_or_else(gone)?
            .write_all(&line)
            .map_err(|_| gone())
    }

    pub fn events(&self, session: &str) -> Receiver<Value> {
        let (tell, events) = mpsc::channel();
        held(&self.desk).events.insert(session.to_owned(), tell);
        events
    }

    pub fn forget(&self, session: &str) {
        held(&self.desk).events.remove(session);
    }

    pub fn close(&self) {
        let _ = self.send(None, "Browser.close", json!({}));
        held(&self.writer).take();
        let started = Instant::now();
        let mut child = held(&self.child);
        while started.elapsed() < GRACE {
            if !matches!(child.try_wait(), Ok(None)) {
                break;
            }
            thread::sleep(STEP);
        }
        let _ = child.kill();
        let _ = child.wait();
        let _ = fs::remove_dir_all(&self.profile);
    }
}

fn listen(reader: PipeReader, desk: &Mutex<Desk>) {
    for message in BufReader::new(reader).split(0) {
        let Ok(message) = message else { break };
        let Ok(mut message) = serde_json::from_slice::<Value>(&message) else {
            continue;
        };
        let mut desk = held(desk);
        if let Some(id) = message["id"].as_u64() {
            if let Some(waiting) = desk.waiting.remove(&id) {
                let failed = message["error"]["message"].as_str().map(str::to_owned);
                let _ = waiting.send(failed.map_or_else(|| Ok(message["result"].take()), Err));
            }
        } else if let Some(session) = message["sessionId"].as_str()
            && let Some(events) = desk.events.get(session)
        {
            let _ = events.send(message);
        }
    }
    let mut desk = held(desk);
    desk.gone = true;
    desk.waiting.clear();
    desk.events.clear();
}
