use std::io::{stdin, stdout};
use std::process::ExitCode;

use mocha::desk::Desk;
use mocha_core::board::Note;
use mocha_core::{Error, Result};
use mocha_infra::bridge;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Request {
    Ideas,
    Add {
        idea: String,
        url: String,
        link: Option<String>,
        note: Option<String>,
        #[serde(default)]
        folder: String,
    },
}

pub fn run() -> ExitCode {
    let asked = bridge::read(stdin().lock()).map_err(Error::from);
    let told = asked.and_then(|asked| answer(&Desk::open()?, serde_json::from_value(asked)?));
    let told = told.unwrap_or_else(|error| json!({ "ok": false, "error": error.to_string() }));
    match bridge::write(stdout().lock(), &told) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn answer(desk: &Desk, asked: Request) -> Result<Value> {
    let vault = &desk.vault;
    match asked {
        Request::Ideas => {
            let ideas = vault.ideas()?.into_iter().map(|idea| {
                let folders = vault.folders(&idea.slug).unwrap_or_default().into_iter();
                let folders: Vec<String> = folders.map(|folder| folder.name).collect();
                json!({ "slug": idea.slug, "name": idea.name, "folders": folders })
            });
            Ok(json!({ "ok": true, "ideas": ideas.collect::<Vec<_>>() }))
        }
        Request::Add {
            idea,
            url,
            link,
            note,
            folder,
        } => {
            let slug = vault.find(&idea)?;
            let added =
                vault.add_reference(&slug, &*desk.net, &url, &folder, Note { note, link })?;
            Ok(json!({
                "ok": true,
                "file": added.reference.file,
                "idea": vault.idea(&slug)?.name,
                "folder": added.reference.folder,
                "existed": added.existed,
            }))
        }
    }
}
