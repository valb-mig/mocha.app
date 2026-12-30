use std::sync::Arc;
use std::thread;
use std::time::Duration;

use mocha_core::blend::device::Device;
use mocha_core::{Error, Result};
use serde_json::{Value, json};

use super::film::{still, whole};
use super::page::{Clip, Page, Shot};
use super::pipe::Pipe;
use super::sheet;

const REACH: &str = include_str!("reach.js");
const TICK: Duration = Duration::from_millis(16);
const LIFT: Duration = Duration::from_millis(120);
const MOVES: u32 = 14;
const OFF_CENTER: f64 = 3.0;
const LONGEST: u64 = 5000;
const SETTLED: &str = "Promise.race([
  new Promise((done) => setTimeout(done, 1500)),
  new Promise((done) => setTimeout(done, 60)).then(() =>
    Promise.allSettled(document.getAnimations()
      .filter((one) => one.playState === 'running' && one.effect.getComputedTiming().endTime !== Infinity)
      .map((one) => one.finished))),
]).then(() => true)";
const KEYS: [(&str, &str, u32); 11] = [
    ("Enter", "\r", 13),
    ("Escape", "", 27),
    ("Tab", "", 9),
    ("Backspace", "", 8),
    ("Delete", "", 46),
    ("Space", " ", 32),
    ("ArrowUp", "", 38),
    ("ArrowDown", "", 40),
    ("ArrowLeft", "", 37),
    ("ArrowRight", "", 39),
    ("Home", "", 36),
];

#[derive(Clone, Debug)]
pub enum Goal {
    On(String),
    By(f64, f64),
}

#[derive(Clone, Debug)]
pub enum Act {
    Click(String),
    Hover(String),
    Drag(String, Goal),
    Write(Option<String>, String),
    Key(String),
    Scroll(Option<String>, f64),
    Wait(u64),
}

pub struct Play {
    pub sheet: Shot,
    pub steps: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Clone, Copy)]
struct Spot {
    x: f64,
    y: f64,
    left: i64,
    top: i64,
}

pub fn play(pipe: Arc<Pipe>, url: &str, device: Device, acts: &[Act]) -> Result<Play> {
    let page = Page::open(pipe.clone(), url, device)?;
    settle(&page)?;
    let least = if page.size().0 > 700 { 2 } else { 3 };
    let columns = sheet::columns(page.size().0.into(), acts.len() + 1, least);
    let area = Clip {
        scale: sheet::fit(page.size().0.into(), columns),
        ..whole(&page)
    };
    let mut stills = vec![still(&page, area, "antes".into())?];
    let mut steps = Vec::new();
    for (index, act) in acts.iter().enumerate() {
        let turn = index + 1;
        let done = perform(&page, act).and_then(|told| settle(&page).map(|()| told));
        let told = done.map_err(|error| Error(format!("passo {turn}: {error}")))?;
        stills.push(still(&page, area, format!("{turn}. {told}"))?);
        steps.push(format!("{turn}. {told}"));
    }
    let errors = page.errors();
    Ok(Play {
        sheet: sheet::lay(pipe, &stills, columns)?,
        steps,
        errors,
    })
}

pub fn settle(page: &Page) -> Result<()> {
    page.evaluate(SETTLED).map(drop)
}

pub fn perform(page: &Page, act: &Act) -> Result<String> {
    match act {
        Act::Click(target) => {
            let spot = reach(page, target)?;
            press(page, spot)?;
            release(page, spot)?;
            Ok(format!("clicou em {target}"))
        }
        Act::Hover(target) => {
            let spot = reach(page, target)?;
            mouse(page, "mouseMoved", spot, false)?;
            Ok(format!("passou o mouse em {target}"))
        }
        Act::Drag(from, goal) => drag(page, from, goal),
        Act::Write(target, text) => {
            if let Some(target) = target {
                let spot = reach(page, target)?;
                press(page, spot)?;
                release(page, spot)?;
            }
            page.send("Input.insertText", json!({ "text": text }))?;
            Ok(format!("digitou \"{text}\""))
        }
        Act::Key(name) => key(page, name),
        Act::Scroll(target, down) => {
            let (width, height) = page.size();
            let middle = Spot {
                x: f64::from(width) / 2.0,
                y: f64::from(height) / 2.0,
                left: 0,
                top: 0,
            };
            let spot = target
                .as_deref()
                .map_or(Ok(middle), |target| reach(page, target))?;
            let wheel = json!({ "type": "mouseWheel", "x": spot.x, "y": spot.y, "deltaX": 0, "deltaY": down });
            page.send("Input.dispatchMouseEvent", wheel)?;
            thread::sleep(LIFT);
            Ok(format!("rolou {down:.0} px"))
        }
        Act::Wait(millis) => {
            thread::sleep(Duration::from_millis((*millis).min(LONGEST)));
            Ok(format!("esperou {millis} ms"))
        }
    }
}

fn reach(page: &Page, target: &str) -> Result<Spot> {
    let found = page.evaluate(&format!("{REACH}({})", json!(target)))?;
    let number = |name: &str| found[name].as_f64();
    let (Some(x), Some(y)) = (number("x"), number("y")) else {
        return Err(Error(format!("nada na tela combina com \"{target}\"")));
    };
    let edge = |name: &str| found[name].as_i64().unwrap_or(0);
    Ok(Spot {
        x,
        y,
        left: edge("left"),
        top: edge("top"),
    })
}

fn mouse(page: &Page, kind: &str, spot: Spot, held: bool) -> Result<()> {
    let button = if held || kind != "mouseMoved" {
        "left"
    } else {
        "none"
    };
    let params = json!({
        "type": kind,
        "x": spot.x,
        "y": spot.y,
        "button": button,
        "buttons": u8::from(held),
        "clickCount": u8::from(kind != "mouseMoved"),
    });
    page.send("Input.dispatchMouseEvent", params).map(drop)
}

fn press(page: &Page, spot: Spot) -> Result<()> {
    mouse(page, "mouseMoved", spot, false)?;
    mouse(page, "mousePressed", spot, true)
}

fn release(page: &Page, spot: Spot) -> Result<()> {
    mouse(page, "mouseReleased", spot, false)
}

fn drag(page: &Page, from: &str, goal: &Goal) -> Result<String> {
    page.send("Input.setInterceptDrags", json!({ "enabled": true }))?;
    let end = match goal {
        Goal::On(target) => Some(reach(page, target)?),
        Goal::By(..) => None,
    };
    let start = reach(page, from)?;
    let end = match (goal, end) {
        (Goal::By(across, down), _) => Spot {
            x: start.x + across,
            y: start.y + down,
            ..start
        },
        (Goal::On(target), Some(_)) => {
            let end = reach(page, target)?;
            reach(page, from)?;
            end
        }
        (Goal::On(_), None) => start,
    };
    page.evaluate("window.__levado = window.__alvo, true")?;
    press(page, start)?;
    thread::sleep(LIFT);
    let mut carried = None;
    for step in 1..=MOVES {
        let part = f64::from(step) / f64::from(MOVES);
        let x = start.x + (end.x - start.x) * part;
        let y = start.y + (end.y - start.y) * part;
        let spot = Spot { x, y, ..start };
        match &carried {
            None => {
                mouse(page, "mouseMoved", spot, true)?;
                carried = caught(page);
                if let Some(data) = &carried {
                    dragged(page, "dragEnter", spot, data)?;
                }
            }
            Some(data) => {
                dragged(page, "dragOver", spot, data)?;
                thread::sleep(TICK);
            }
        }
    }
    if carried.is_none() {
        let off = if matches!(goal, Goal::On(_)) {
            OFF_CENTER
        } else {
            0.0
        };
        for nudge in [1.0, off] {
            let spot = Spot {
                x: end.x + nudge,
                y: end.y + nudge,
                ..end
            };
            mouse(page, "mouseMoved", spot, true)?;
            thread::sleep(LIFT);
        }
    }
    if let Some(data) = &carried {
        dragged(page, "dragOver", end, data)?;
        dragged(page, "drop", end, data)?;
    }
    release(page, end)?;
    page.send("Input.setInterceptDrags", json!({ "enabled": false }))?;
    settle(page)?;
    let now = page.evaluate(
        "(() => { const r = window.__levado.getBoundingClientRect(); return window.__levado.isConnected ? [Math.round(r.x), Math.round(r.y)] : null })()",
    )?;
    let whither = match goal {
        Goal::On(target) => target.clone(),
        Goal::By(across, down) => format!("{across:.0}, {down:.0} px"),
    };
    let told = match (now[0].as_i64(), now[1].as_i64()) {
        (Some(left), Some(top)) if (left - start.left).abs() + (top - start.top).abs() < 2 => {
            "continua no mesmo lugar".to_owned()
        }
        (Some(left), Some(top)) => {
            format!(
                "foi de ({}, {}) para ({left}, {top})",
                start.left, start.top
            )
        }
        _ => "saiu da página ou foi recriado".to_owned(),
    };
    Ok(format!("arrastou {from} até {whither}: {told}"))
}

fn caught(page: &Page) -> Option<Value> {
    Some(page.wait("Input.dragIntercepted", TICK)?["params"]["data"].take())
}

fn dragged(page: &Page, kind: &str, spot: Spot, data: &Value) -> Result<()> {
    let params = json!({ "type": kind, "x": spot.x, "y": spot.y, "data": data });
    page.send("Input.dispatchDragEvent", params).map(drop)
}

fn key(page: &Page, name: &str) -> Result<String> {
    let strokes = strokes(name).ok_or_else(|| {
        let all = KEYS.map(|(key, ..)| key).join(", ");
        Error(format!(
            "tecla desconhecida: {name}. Há: {all}. Para texto, use digitar"
        ))
    })?;
    let told = format!("apertou {}", strokes[0]["code"].as_str().unwrap_or(name));
    for stroke in strokes {
        page.send("Input.dispatchKeyEvent", stroke)?;
    }
    Ok(told)
}

pub fn strokes(name: &str) -> Option<[Value; 2]> {
    let known = KEYS.iter().find(|(key, ..)| key.eq_ignore_ascii_case(name));
    let (key, text, code) = *known?;
    let spelled = if key == "Space" { " " } else { key };
    let base = json!({ "key": spelled, "code": key, "windowsVirtualKeyCode": code });
    Some(["keyDown", "keyUp"].map(|kind| {
        let mut stroke = base.clone();
        stroke["type"] = kind.into();
        if kind == "keyDown" && !text.is_empty() {
            stroke["text"] = text.into();
        }
        stroke
    }))
}
