use mocha_core::vault::{Change, Origin};
use mocha_core::{Error, Result, path};
use serde_json::{Value, json};

use super::input;
use crate::report::{self, merge, put};
use mocha::desk::Desk;

fn pick(desk: &Desk, idea: &str, version: Option<u32>) -> Result<(String, u32)> {
    let slug = desk.vault.find(idea)?;
    let version = desk.vault.pick(&slug, version)?;
    Ok((slug, version))
}

pub fn read(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Blend = input::parse(given)?;
    let (slug, version) = pick(desk, &given.ideia, given.versao)?;
    report::blend::map(desk, &slug, version, &given.arquivos, given.incluir_html)
}

pub fn create(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::NewBlend = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let origin = match given.a_partir_de {
        None if desk.vault.idea(&slug)?.versions.is_empty() => Origin::Starter {
            kit: given.kit.unwrap_or(true),
        },
        None => Origin::Newest,
        Some(0) => Origin::Starter {
            kit: given.kit.unwrap_or(true),
        },
        Some(version) => Origin::Version(version),
    };
    Ok(report::blend::head(
        desk,
        &desk.vault.create_blend(&slug, origin, &given.notas)?,
    ))
}

pub fn organize(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Screens = input::parse(given)?;
    if given.telas.is_empty() {
        return Err(Error::new("argumentos inválidos: telas vazio"));
    }
    let (slug, version) = pick(desk, &given.ideia, given.versao)?;
    let changes = given.telas.into_iter().map(|screen| Change {
        file: screen.arquivo,
        group: screen.grupo,
        status: screen.estado.map(input::State::status),
    });
    let blend = desk.vault.organize(&slug, version, changes.collect())?;
    let mut told = json!({ "versao": blend.version });
    merge(&mut told, report::blend::screens(&blend));
    Ok(told)
}

pub fn write(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::File = input::parse(given)?;
    let (slug, version) = pick(desk, &given.ideia, given.versao)?;
    let file = desk
        .vault
        .write(&slug, version, &given.arquivo, &given.conteudo)?;
    let place = desk.abs(&path::join(&[&path::blend(&slug, version), &file]));
    let issues = desk.vault.check(&slug, version)?;
    let own = issues
        .iter()
        .filter(|issue| issue.file == file)
        .map(report::blend::issue);
    let own: Vec<String> = own.collect();
    let mut told = json!({ "versao": version, "arquivo": place });
    put(&mut told, "avisos", (!own.is_empty()).then_some(own));
    Ok(told)
}

pub fn comments(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Comments = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let versions = match given.versao {
        Some(version) => vec![version],
        None => desk.vault.idea(&slug)?.versions,
    };
    let mut told = Vec::new();
    for version in versions {
        let blend = desk.vault.blend(&slug, version)?;
        let mut comments = desk.vault.comments(&slug, version);
        comments.retain(|comment| comment.open() || given.incluir_resolvidos);
        told.extend(
            comments
                .iter()
                .map(|comment| report::blend::comment(desk, &blend, comment)),
        );
    }
    Ok(if told.is_empty() {
        "nenhum comentário aberto".into()
    } else {
        told.into()
    })
}

pub fn resolve(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Resolve = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let done = desk
        .vault
        .resolve(&slug, given.versao, &given.id, &given.resposta)?;
    let mut told = json!({ "id": done.id, "versao": given.versao });
    put(&mut told, "resolvido", done.resolved_at);
    put(&mut told, "resposta", done.answer);
    Ok(told)
}

pub fn check(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Version = input::parse(given)?;
    let (slug, version) = pick(desk, &given.ideia, given.versao)?;
    desk.vault.build(&slug, version)?;
    let components = desk.vault.components(&slug, version)?;
    let issues = desk.vault.check(&slug, version)?;
    let issues: Vec<String> = issues.iter().map(report::blend::issue).collect();
    let mut told = json!({
        "versao": version,
        "componentes": report::list(components.iter().map(|found| report::blend::component(found, true))),
        "avisos": if issues.is_empty() { json!("nenhum") } else { json!(issues) },
    });
    let bare = "versão sem componentes/: crie os componentes antes das telas";
    put(&mut told, "nota", components.is_empty().then_some(bare));
    Ok(told)
}

pub fn tokens(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::NewTokens = input::parse(given)?;
    let (slug, version) = pick(desk, &given.ideia, given.versao)?;
    let saved = desk.vault.write_tokens(&slug, version, given.tokens)?;
    let place = desk.abs(&path::blend(&slug, version));
    Ok(json!({ "versao": version, "pasta": place, "tokens": saved }))
}
