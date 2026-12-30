use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mocha_core::{Error, Result};
use serde_json::json;

use super::page::{Clip, Page, Shot};
use super::pipe::Pipe;

pub const SIZES: [u32; 8] = [16, 24, 32, 48, 64, 128, 256, 512];

const DRAWING: &str = "<style>
body { display: grid; grid-template-columns: 1fr 1fr; margin: 0; font: 600 14px/1 system-ui, sans-serif }
section { display: flex; flex-direction: column; align-items: center; gap: 24px; padding: 32px }
.escuro { background: #141414; color: #ddd } .claro { background: #f4f4f2; color: #333 }
.grande { width: 360px; height: 360px; object-fit: contain }
.fila { display: flex; align-items: center; gap: 20px } .fila img { object-fit: contain }
.mono { display: flex; align-items: center; gap: 20px; min-height: 72px }
</style>";

pub fn drawing(pipe: Arc<Pipe>, svg: &str, small: &[u32], symbol: Option<&str>) -> Result<Shot> {
    let image =
        |svg: &str, size: u32| format!("<img width={size} height={size} src='{}'>", inline(svg));
    let side = |class: &str, name: &str, color: &str| {
        let row: String = small.iter().map(|size| image(svg, *size)).collect();
        let mono = symbol.map(|symbol| {
            let symbol = symbol.replace("currentColor", color);
            format!(
                "<div class=mono>{}{}</div>",
                image(&symbol, 72),
                image(&symbol, 24)
            )
        });
        format!(
            "<section class={class}>{name}<img class=grande src='{}'><div class=fila>{row}</div>{}</section>",
            inline(svg),
            mono.unwrap_or_default()
        )
    };
    let html = format!(
        "<!doctype html><meta charset=utf-8>{DRAWING}{}{}",
        side("escuro", "fundo escuro", "#fff"),
        side("claro", "fundo claro", "#000")
    );
    let tallest = small.iter().copied().max().unwrap_or(0);
    let extra = if symbol.is_some() { 96 } else { 0 };
    let (width, height) = (1200, 486 + tallest + extra);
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

pub fn raster(pipe: Arc<Pipe>, svg: &str) -> Result<Vec<(u32, Vec<u8>)>> {
    let page = Page::blank(pipe, (512, 512))?;
    let clear = json!({ "color": { "r": 0, "g": 0, "b": 0, "a": 0 } });
    page.send("Emulation.setDefaultBackgroundColorOverride", clear)?;
    let drawn = SIZES.iter().map(|size| {
        page.fill(&format!(
            "<style>body {{ margin: 0 }} img {{ display: block }}</style><img width={size} height={size} src='{}'>",
            inline(svg)
        ))?;
        let side = f64::from(*size);
        let png = page.clip(Clip { x: 0.0, y: 0.0, width: side, height: side, scale: 1.0 })?;
        let png = STANDARD.decode(png).map_err(|error| Error(error.to_string()))?;
        Ok((*size, png))
    });
    drawn.collect()
}

fn inline(svg: &str) -> String {
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg))
}
