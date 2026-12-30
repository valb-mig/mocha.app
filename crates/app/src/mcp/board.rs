use std::path::Path;

use mocha_core::board::Note;
use mocha_core::{Error, Result, path};
use serde_json::{Value, json};

use super::input;
use crate::report::{self, put};
use mocha::desk::Desk;

pub fn add(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::NewReference = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let note = Note {
        note: given.nota,
        link: given.link,
    };
    let added = desk
        .vault
        .add_reference(&slug, &*desk.net, &given.url, &given.pasta, note)?;
    let reference = added.reference;
    let mut told = json!({ "arquivo": desk.abs(&reference.path) });
    put(
        &mut told,
        "pasta",
        Some(reference.folder).filter(|folder| !folder.is_empty()),
    );
    put(&mut told, "link", reference.link);
    put(&mut told, "nota", reference.note);
    put(&mut told, "ja_estava", added.existed.then_some(true));
    Ok(told)
}

pub fn read(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Board = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let images = |folder: &str| {
        let found = desk.vault.references(&slug, folder)?;
        Ok::<_, Error>(report::list(
            found.iter().map(|image| report::board::image(desk, image)),
        ))
    };
    if !given.pasta.is_empty() {
        let folder = desk.vault.find_folder(&slug, &given.pasta)?;
        let place = desk.abs(&path::board(&slug, &folder));
        return Ok(json!({ "pasta": folder, "caminho": place, "imagens": images(&folder)? }));
    }
    let folders = desk.vault.folders(&slug)?.into_iter().map(|folder| {
        json!({ "nome": folder.name, "imagens": folder.count, "caminho": desk.abs(&folder.path) })
    });
    Ok(json!({
        "quadro": desk.abs(&path::board(&slug, "")),
        "pastas": report::list(folders),
        "fora_de_pasta": images("")?,
    }))
}

pub fn shift(desk: &Desk, given: &Value) -> Result<Value> {
    let given: input::Move = input::parse(given)?;
    let slug = desk.vault.find(&given.ideia)?;
    let id = locate(desk, &slug, &given.referencia)?;
    let moved = desk.vault.move_reference(&slug, &id, &given.pasta)?;
    let folder = if moved.folder.is_empty() {
        "(fora de pasta)".into()
    } else {
        moved.folder
    };
    Ok(json!({ "arquivo": desk.abs(&moved.path), "pasta": folder }))
}

fn locate(desk: &Desk, slug: &str, given: &str) -> Result<String> {
    let board = desk.disk.place(&path::board(slug, ""));
    let inner = Path::new(given)
        .strip_prefix(&board)
        .unwrap_or(Path::new(given));
    let inner = inner.to_string_lossy().replace('\\', "/");
    let all = desk.vault.board(slug)?;
    if let Some(found) = all.iter().find(|reference| reference.id == inner) {
        return Ok(found.id.clone());
    }
    let named: Vec<&str> = all
        .iter()
        .filter(|reference| reference.file == path::name(&inner))
        .map(|reference| reference.id.as_str())
        .collect();
    match named[..] {
        [] => Err(Error(format!("referência não encontrada: {given}"))),
        [only] => Ok(only.to_owned()),
        _ => Err(Error(format!(
            "\"{given}\" existe em mais de uma pasta: {}",
            named.join(", ")
        ))),
    }
}
