use mocha_core::idea::Kind;
use mocha_core::{Result, path};
use serde_json::{Value, json};

use super::input;
use crate::desk::Desk;
use crate::report;

const MOST: usize = 10;

pub fn list(desk: &Desk, _: &Value) -> Result<Value> {
    Ok(report::list(
        desk.vault.ideas()?.iter().map(report::idea::brief),
    ))
}

pub fn search(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Query = input::parse(given)?;
    let mut matches = desk.vault.search(&given.consulta)?;
    if matches.is_empty() {
        return Ok(format!("nenhuma ideia bate com \"{}\"", given.consulta).into());
    }
    matches.truncate(MOST);
    Ok(json!(matches))
}

pub fn read(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Idea = input::parse(given)?;
    Ok(report::idea::page(desk, &desk.vault.find(&given.ideia)?)?.into())
}

pub fn create(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::NewIdea = input::parse(given)?;
    let kind = match given.tipo {
        input::Kind::Aplicacao => Kind::App,
        input::Kind::Peca => Kind::Piece,
    };
    let idea = desk.vault.create(&given.nome, kind)?;
    Ok(json!({
        "slug": idea.slug,
        "nome": idea.name,
        "tipo": report::idea::kind(idea.kind),
        "pasta": desk.abs(&path::idea(&idea.slug)),
    }))
}

pub fn topic(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Topic = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let topic = desk
        .vault
        .write_topic(&slug, &given.titulo, &given.conteudo)?;
    Ok(json!({ "titulo": topic.title, "arquivo": desk.abs(&topic.path) }))
}
