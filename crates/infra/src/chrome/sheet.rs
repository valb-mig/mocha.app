use std::sync::Arc;

use mocha_core::{Result, text};

use super::page::{Clip, Page, Shot};
use super::pipe::Pipe;

const WIDE: u32 = 1440;
const GAP: u32 = 16;
const LABEL: u32 = 34;
const TALLEST: u32 = 4000;

pub struct Still {
    pub png: String,
    pub label: String,
    pub width: u32,
    pub height: u32,
}

pub fn fit(width: f64, columns: u32) -> f64 {
    let room = f64::from((WIDE - GAP * (columns + 1)) / columns);
    (room / width).min(1.0)
}

pub fn columns(width: f64, count: usize, least: u32) -> u32 {
    let natural = f64::from(WIDE) / (width + f64::from(GAP));
    let most = u32::try_from(count).unwrap_or(least).max(1);
    (natural as u32).max(least).min(most)
}

pub fn lay(pipe: Arc<Pipe>, stills: &[Still], columns: u32) -> Result<Shot> {
    let rows = stills.chunks(columns.max(1) as usize);
    let tall =
        rows.map(|row| row.iter().map(|still| still.height).max().unwrap_or(0) + LABEL + GAP);
    let height = (tall.sum::<u32>() + GAP).min(TALLEST);
    let across = |still: &Still| still.width + GAP;
    let widest = stills
        .chunks(columns.max(1) as usize)
        .map(|row| row.iter().map(across).sum());
    let width = widest.max().unwrap_or(0) + GAP;
    let figures: String = stills.iter().map(figure).collect();
    let html = format!(
        "<!doctype html><meta charset=utf-8><style>
body {{ display: grid; grid-template-columns: repeat({columns}, max-content); gap: {GAP}px; margin: {GAP}px; background: #2a2a2a; color: #fff; font: 600 15px/1.2 system-ui, sans-serif }}
figure {{ margin: 0 }} img {{ display: block }} figcaption {{ height: {LABEL}px; overflow: hidden }}
</style>{figures}"
    );
    let page = Page::blank(pipe, (width, height))?;
    page.fill(&html)?;
    let whole = Clip {
        x: 0.0,
        y: 0.0,
        width: width.into(),
        height: height.into(),
        scale: 1.0,
    };
    Ok(Shot {
        png: page.clip(whole)?,
        width,
        height,
        cut: false,
    })
}

fn figure(still: &Still) -> String {
    let Still {
        png,
        label,
        width,
        height,
    } = still;
    let label = text::escape(label);
    format!(
        "<figure style='width:{width}px'><figcaption>{label}</figcaption><img width={width} height={height} src='data:image/png;base64,{png}'></figure>"
    )
}
