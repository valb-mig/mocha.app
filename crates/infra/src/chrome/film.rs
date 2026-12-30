use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use mocha_core::blend::device::Device;
use mocha_core::{Error, Result};
use serde_json::{Value, json};

use super::act::{self, Act};
use super::page::{Clip, Page, Shot};
use super::pipe::Pipe;
use super::sheet::{self, Still};

const HOLD: &str = include_str!("hold.js");
const READ: &str = include_str!("film.js");
const SETTLE: Duration = Duration::from_millis(400);
const SCRIPTED: u64 = 1200;
const PAD: f64 = 24.0;
const LEAST: f64 = 160.0;

pub struct Film {
    pub sheet: Shot,
    pub report: Value,
}

pub struct Take<'t> {
    pub after: Option<&'t Act>,
    pub area: Option<&'t str>,
    pub frames: u32,
}

pub fn shoot(pipe: Arc<Pipe>, url: &str, device: Device, take: &Take) -> Result<Film> {
    let entry = take.after.is_none();
    let script = if entry {
        format!("{HOLD}\nwindow.__mocha.hold()")
    } else {
        HOLD.to_owned()
    };
    let page = Page::prepared(pipe.clone(), url, device.size(), Some(&script))?;
    if let Some(act) = take.after {
        act::settle(&page)?;
        page.evaluate("window.__mocha.hold(true)")?;
        act::perform(&page, act)?;
    } else {
        page.evaluate("window.__mocha.hold()")?;
    }
    thread::sleep(SETTLE);
    let mut report = page.evaluate(READ)?;
    let total = report["total"].as_u64().unwrap_or(0);
    let area = match take.area {
        Some(selector) => element(&page, selector)?,
        None => around(&report["area"], page.size()),
    };
    if let Some(told) = report.as_object_mut() {
        told.remove("area");
    }
    let least = if area.width > 700.0 { 3 } else { 4 };
    let columns = sheet::columns(area.width, take.frames as usize, least);
    let area = Clip {
        scale: sheet::fit(area.width, columns),
        ..area
    };
    let mut stills = Vec::new();
    let started = Instant::now();
    for frame in 0..take.frames {
        let part = f64::from(frame) / f64::from((take.frames - 1).max(1));
        let label = if total > 0 {
            let at = total as f64 * part;
            page.evaluate(&format!("window.__mocha.seek({at})"))?;
            format!("{at:.0} ms")
        } else {
            let due = Duration::from_millis((SCRIPTED as f64 * part) as u64);
            thread::sleep(due.saturating_sub(started.elapsed()));
            format!("{} ms", started.elapsed().as_millis())
        };
        stills.push(still(&page, area, label)?);
    }
    if total == 0 {
        let first = &stills[0].png;
        let moved = stills.iter().any(|still| still.png != *first);
        report["por_script"] = json!(moved);
    }
    let errors = page.errors();
    if !errors.is_empty() {
        report["erros"] = json!(errors);
    }
    Ok(Film {
        sheet: sheet::lay(pipe, &stills, columns)?,
        report,
    })
}

pub fn still(page: &Page, area: Clip, label: String) -> Result<Still> {
    let scaled = |size: f64| (size * area.scale).round() as u32;
    let (width, height) = (scaled(area.width), scaled(area.height));
    Ok(Still {
        png: page.clip(area)?,
        label,
        width,
        height,
    })
}

pub fn whole(page: &Page) -> Clip {
    let (width, height) = page.size();
    Clip {
        x: 0.0,
        y: 0.0,
        width: width.into(),
        height: height.into(),
        scale: 1.0,
    }
}

fn element(page: &Page, selector: &str) -> Result<Clip> {
    let quoted = json!(selector);
    let script = format!(
        "(() => {{ const el = document.querySelector({quoted}); if (!el) return null; const r = el.getBoundingClientRect(); return {{ left: r.left, top: r.top, right: r.right, bottom: r.bottom }} }})()"
    );
    let found = page.evaluate(&script)?;
    if found.is_null() {
        return Err(Error(format!("nada na tela combina com \"{selector}\"")));
    }
    Ok(around(&found, page.size()))
}

fn around(area: &Value, size: (u32, u32)) -> Clip {
    let (width, height) = (f64::from(size.0), f64::from(size.1));
    let whole = Clip {
        x: 0.0,
        y: 0.0,
        width,
        height,
        scale: 1.0,
    };
    let side = |name: &str| area[name].as_f64();
    let (Some(left), Some(top), Some(right), Some(bottom)) =
        (side("left"), side("top"), side("right"), side("bottom"))
    else {
        return whole;
    };
    let (x, y) = (
        (left - PAD).clamp(0.0, width),
        (top - PAD).clamp(0.0, height),
    );
    let clip = Clip {
        x: x.min(width - LEAST).floor(),
        y: y.min(height - LEAST).floor(),
        width: (right + PAD - x).clamp(LEAST, width).ceil(),
        height: (bottom + PAD - y).clamp(LEAST, height).ceil(),
        scale: 1.0,
    };
    let clip = Clip {
        width: clip.width.min(width - clip.x),
        height: clip.height.min(height - clip.y),
        ..clip
    };
    if clip.width * clip.height > 0.6 * width * height {
        whole
    } else {
        clip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_closes_in_on_what_moves() {
        let area = json!({ "left": 100, "top": 50, "right": 300, "bottom": 250 });
        let clip = around(&area, (1440, 900));
        assert_eq!(
            (clip.x, clip.y, clip.width, clip.height),
            (76.0, 26.0, 248.0, 248.0)
        );
        let big = json!({ "left": -500, "top": 0, "right": 1400, "bottom": 900 });
        assert_eq!(around(&big, (1440, 900)).width, 1440.0);
        let edge = json!({ "left": 1435, "top": 895, "right": 1700, "bottom": 1200 });
        let clip = around(&edge, (1440, 900));
        assert!(clip.x + clip.width <= 1440.0 && clip.y + clip.height <= 900.0);
        assert_eq!(around(&Value::Null, (390, 844)).height, 844.0);
    }
}
