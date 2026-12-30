mod act;
mod draw;
mod film;
mod live;
mod page;
mod pipe;
mod sheet;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use std::{env, fs, process};

use mocha_core::blend::device::Device;
use mocha_core::{Error, Result};
use serde_json::Value;

use crate::os;
use page::Page;
use pipe::Pipe;

pub use act::{Act, Goal, Play};
pub use draw::SIZES;
pub use film::{Film, Take};
pub use live::{Beat, Frames, Live, Press};
pub use page::Shot;

const IDLE: Duration = Duration::from_secs(120);
const FLAGS: [&str; 10] = [
    "--headless=new",
    "--remote-debugging-pipe",
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-gpu",
    "--hide-scrollbars",
    "--mute-audio",
    "--password-store=basic",
    "--use-mock-keychain",
    "about:blank",
];

#[derive(Clone, Default)]
pub struct Chrome {
    slot: Arc<Mutex<Option<Open>>>,
}

struct Open {
    pipe: Arc<Pipe>,
    used: Instant,
}

impl Chrome {
    pub fn shot(&self, url: &str, device: Device, full: bool) -> Result<Shot> {
        Page::open(self.pipe()?, url, device)?.shot(full)
    }

    pub fn inspect(&self, url: &str, device: Device) -> Result<Value> {
        Page::open(self.pipe()?, url, device)?.inspect()
    }

    pub fn film(&self, url: &str, device: Device, take: &Take) -> Result<Film> {
        film::shoot(self.pipe()?, url, device, take)
    }

    pub fn play(&self, url: &str, device: Device, acts: &[Act]) -> Result<Play> {
        act::play(self.pipe()?, url, device, acts)
    }

    pub fn drawing(&self, svg: &str, small: &[u32], symbol: Option<&str>) -> Result<Shot> {
        draw::drawing(self.pipe()?, svg, small, symbol)
    }

    pub fn raster(&self, svg: &str) -> Result<Vec<(u32, Vec<u8>)>> {
        draw::raster(self.pipe()?, svg)
    }

    pub fn live(&self, url: &str, size: (u32, u32)) -> Result<(Live, Frames)> {
        Live::open(self.clone(), self.pipe()?, url, size)
    }

    pub fn cover(&self, url: &str, device: Device, width: u32) -> Result<Vec<u8>> {
        let page = Page::open(self.pipe()?, url, device)?;
        act::settle(&page)?;
        page.cover(width)
    }

    fn touch(&self) {
        if let Some(open) = self
            .slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            open.used = Instant::now();
        }
    }

    pub fn close(&self) {
        let open = self
            .slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(open) = open {
            open.pipe.close();
        }
    }

    fn pipe(&self) -> Result<Arc<Pipe>> {
        let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(open) = slot.as_mut().filter(|open| open.pipe.alive()) {
            open.used = Instant::now();
            return Ok(open.pipe.clone());
        }
        let pipe = Arc::new(Pipe::open(&locate()?, &FLAGS)?);
        *slot = Some(Open {
            pipe: pipe.clone(),
            used: Instant::now(),
        });
        let watched = self.clone();
        let watch = pipe.clone();
        thread::spawn(move || watched.rest(&watch));
        Ok(pipe)
    }

    fn rest(&self, watched: &Arc<Pipe>) {
        let mut left = IDLE;
        while !left.is_zero() {
            thread::sleep(left);
            let slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
            match slot
                .as_ref()
                .filter(|open| Arc::ptr_eq(&open.pipe, watched))
            {
                Some(open) => left = IDLE.saturating_sub(open.used.elapsed()),
                None => return,
            }
        }
        self.close();
    }
}

fn locate() -> Result<PathBuf> {
    if let Some(given) = env::var_os("MOCHA_CHROME").filter(|given| !given.is_empty()) {
        return Ok(given.into());
    }
    let dirs = env::var_os("PATH").unwrap_or_default();
    let dirs: Vec<PathBuf> = env::split_paths(&dirs).collect();
    let named = os::BROWSERS
        .iter()
        .flat_map(|name| dirs.iter().map(move |dir| dir.join(name)));
    let mut places = named.chain(os::browsers());
    places.find(|place| place.is_file()).ok_or_else(|| {
        Error::new("nenhum Chrome ou Chromium no sistema. Instale um deles ou aponte o executável em MOCHA_CHROME.")
    })
}

fn profile() -> Result<PathBuf> {
    static OPENED: AtomicUsize = AtomicUsize::new(0);
    let turn = OPENED.fetch_add(1, Ordering::Relaxed);
    let stamp = mocha_core::time::now() as u64;
    let name = format!("mocha-chrome-{}-{stamp}-{turn}", process::id());
    let dir = env::temp_dir().join(name);
    fs::create_dir(&dir)?;
    Ok(dir)
}
