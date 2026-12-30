use mocha_core::blend::device::Device;
use mocha_core::blend::drawing;
use mocha_core::blend::icon::{self, LIBRARIES, Library};
use mocha_core::web::Web;
use mocha_core::{Error, Result};
use mocha_infra::mcp;
use serde_json::{Value, json};

use super::input::{self, Subject};
use crate::report::{merge, put};
use mocha::desk::Desk;

pub fn guide(_: &Desk, given: &Value) -> Result<Value> {
    let given: input::Guide = input::parse(given)?;
    let text = match given.topico {
        Subject::Blend => include_str!("guide/blend.md"),
        Subject::Movimento => include_str!("guide/motion.md"),
        Subject::Desenho => include_str!("guide/drawing.md"),
        Subject::Peca => include_str!("guide/piece.md"),
        Subject::Comentarios => include_str!("guide/comments.md"),
        Subject::Referencias => include_str!("guide/board.md"),
    };
    Ok(text.trim().into())
}

pub fn icons(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::FindIcon = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let version = desk.vault.pick(&slug, given.versao)?;
    let own = desk.vault.tokens(&slug, version)?.icons;
    let missing = || {
        let known = LIBRARIES.iter().map(known).collect::<Vec<_>>().join("; ");
        Error(format!(
            "a versão v{version} não tem biblioteca de ícones. Se o projeto já usa uma, use a mesma; senão pergunte ao usuário ou escolha e grave em icons com definir_tokens. Conhecidas: {known}"
        ))
    };
    let library = given.biblioteca.or(own).ok_or_else(missing)?;
    let found = desk.net.icons(&library, &given.consulta)?;
    let none = format!("nada para \"{}\" em {library}", given.consulta);
    let found = if found.is_empty() {
        json!(none)
    } else {
        json!(found)
    };
    Ok(json!({ "biblioteca": library, "icones": found }))
}

fn known(library: &Library) -> String {
    let Library { prefix, name, uses } = library;
    let uses = if uses.is_empty() {
        String::new()
    } else {
        format!(": {uses}")
    };
    format!("{prefix} ({name}{uses})")
}

pub fn icon(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::NewIcon = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let version = desk.vault.pick(&slug, given.versao)?;
    let own = desk.vault.tokens(&slug, version)?.icons;
    let (prefix, name) = icon::id(&given.icone, own.as_deref())?;
    let svg = desk.net.icon(prefix, name)?;
    let added = desk.vault.add_icon(&slug, version, &given.nome, svg)?;
    let mut told = json!({
        "versao": version,
        "arquivo": desk.abs(&added.path),
        "variavel": added.var(),
        "icone": format!("{prefix}:{name}"),
    });
    let other = own.as_deref().filter(|own| *own != prefix);
    let warning = other.map(|own| format!("a versão usa {own}; este ícone é de {prefix}"));
    put(&mut told, "aviso", warning);
    Ok(told)
}

pub fn shots(desk: &Desk, given: &Value) -> Result<Vec<Value>> {
    let given: input::Look = input::parse(given)?;
    let view = desk.view(&given.ideia, given.versao, given.arquivo.as_deref())?;
    let mut content = Vec::new();
    if view.drawing {
        let shot = desk.shot(&view, Device::Desktop, false)?;
        let issues = drawing::check(&view.source);
        let told = json!({ "desenho": view.label, "avisos": issues });
        return Ok(vec![mcp::png(&shot.png), mcp::text(&told.to_string())]);
    }
    for device in given.dispositivo.all() {
        let shot = desk.shot(&view, *device, given.inteira)?;
        let cut = if shot.cut { ", cortada na altura" } else { "" };
        let size = format!("{}x{}px{cut}", shot.width, shot.height);
        content.push(mcp::png(&shot.png));
        content.push(mcp::text(&format!(
            "{} em {}, {size}",
            view.label,
            device.name()
        )));
    }
    Ok(content)
}

pub fn inspect(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Look = input::parse(given)?;
    let view = desk.view(&given.ideia, given.versao, given.arquivo.as_deref())?;
    let mut reports = Vec::new();
    for device in given.dispositivo.all() {
        let mut told = json!({ "tela": view.label, "dispositivo": device.name() });
        merge(&mut told, desk.inspect(&view, *device)?);
        if told["problemas"].as_array().is_some_and(Vec::is_empty) {
            told["problemas"] = "nenhum".into();
        }
        reports.push(told);
    }
    Ok(if reports.len() == 1 {
        reports.remove(0)
    } else {
        reports.into()
    })
}
