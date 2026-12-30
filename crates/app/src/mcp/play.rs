use mocha_core::{Error, Result, path};
use mocha_infra::chrome::{Act, Take};
use mocha_infra::mcp;
use serde_json::{Value, json};

use super::input;
use crate::desk::Desk;
use crate::report::{self, put};

const FRAMES: u32 = 6;
const MOST: usize = 12;

pub fn film(desk: &Desk, given: &Value) -> Result<Vec<Value>> {
    let given: input::Film = input::parse(given)?;
    let view = desk.view(&given.ideia, given.versao, given.arquivo.as_deref())?;
    let after = given.depois_de.map(Act::try_from).transpose()?;
    let frames = given.quadros.unwrap_or(FRAMES).clamp(2, MOST as u32);
    let take = Take {
        after: after.as_ref(),
        area: given.area.as_deref(),
        frames,
    };
    let film = desk.film(&view, given.dispositivo, &take)?;
    let slug = desk.vault.find(&given.ideia)?;
    let version = desk.vault.pick(&slug, given.versao)?;
    let sheet = desk
        .vault
        .read(&slug, version, "componentes.css")
        .unwrap_or_default();
    let source = format!("{}{sheet}", view.source);
    let mut told = film.report;
    let warnings = report::motion::warnings(&told, after.is_some(), &source);
    put(
        &mut told,
        "avisos",
        (!warnings.is_empty()).then_some(warnings),
    );
    if told["total"] == 0 {
        told["nota"] = if told["por_script"] == true {
            "o movimento vem de JS quadro a quadro: os quadros são em tempo real".into()
        } else {
            "nada se moveu".into()
        };
    }
    answer(&film.sheet.png, &told)
}

pub fn play(desk: &Desk, given: &Value) -> Result<Vec<Value>> {
    let given: input::Play = input::parse(given)?;
    if given.passos.is_empty() || given.passos.len() > MOST {
        return Err(Error(format!(
            "argumentos inválidos: passos vai de 1 a {MOST}"
        )));
    }
    let view = desk.view(&given.ideia, given.versao, given.arquivo.as_deref())?;
    let acts = given
        .passos
        .into_iter()
        .map(Act::try_from)
        .collect::<Result<Vec<_>>>()?;
    let play = desk.play(&view, given.dispositivo, &acts)?;
    let mut told = json!({ "tela": view.label, "passos": play.steps });
    put(
        &mut told,
        "erros_de_js",
        (!play.errors.is_empty()).then_some(play.errors),
    );
    answer(&play.sheet.png, &told)
}

pub fn icon(desk: &Desk, given: &Value) -> Result<Vec<Value>> {
    let given: input::AppIcon = input::parse(given)?;
    if path::ext(&given.arquivo) != "svg" {
        return Err(Error(format!(
            "o ícone parte de um .svg: {}",
            given.arquivo
        )));
    }
    let icon = desk.icon(
        &given.ideia,
        given.versao,
        &given.arquivo,
        given.simbolo.as_deref(),
    )?;
    let mut told = json!({ "arquivos": icon.files });
    put(
        &mut told,
        "avisos",
        (!icon.issues.is_empty()).then_some(icon.issues),
    );
    answer(&icon.sheet.png, &told)
}

fn answer(png: &str, told: &Value) -> Result<Vec<Value>> {
    Ok(vec![
        mcp::png(png),
        mcp::text(&serde_json::to_string_pretty(told)?),
    ])
}
