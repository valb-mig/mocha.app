mod args;

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use clap::Parser;
use mocha_core::idea::Idea;
use mocha_core::{Error, Result, path};
use mocha_infra::os;
use serde_json::{Value, json};

use crate::{mcp, report};
use args::{Args, Place, Task};
use mocha::desk::Desk;

pub fn run() -> ExitCode {
    let args = Args::parse();
    let done = Desk::open().and_then(|desk| {
        let done = act(&desk, args);
        desk.close();
        done
    });
    done.unwrap_or_else(|error| {
        eprintln!("mocha: {error}");
        ExitCode::FAILURE
    })
}

fn act(desk: &Desk, args: Args) -> Result<ExitCode> {
    let json = args.json;
    let Some(task) = args.task else {
        return window(None);
    };
    match task {
        Task::Abrir { idea } => return window(Some(desk.vault.find(&idea)?)),
        Task::Listar { query } => list(desk, query.as_deref(), json)?,
        Task::Ler { idea } => {
            let page = report::idea::page(desk, &desk.vault.find(&idea)?)?;
            say(json, &json!({ "texto": page }), &page);
        }
        Task::Verificar(place) => return check(desk, &place, json),
        Task::Print {
            place,
            file,
            device,
            full,
            output,
        } => {
            let view = desk.view(&place.idea, place.version, file.as_deref())?;
            let shot = desk.shot(&view, device.into(), full)?;
            let output = output.unwrap_or_else(|| named(&view.label));
            let png = STANDARD
                .decode(shot.png)
                .map_err(|error| Error(error.to_string()))?;
            let failed = |error| Error(format!("{}: {error}", output.display()));
            fs::write(&output, png).map_err(failed)?;
            let told = json!({ "arquivo": output, "largura": shot.width, "altura": shot.height });
            say(json, &told, &output.display().to_string());
        }
        Task::Mcp => mcp::serve(desk.clone())?,
    }
    Ok(ExitCode::SUCCESS)
}

fn window(slug: Option<String>) -> Result<ExitCode> {
    os::window(slug.as_deref())
        .map_err(|error| Error(format!("não consegui abrir a janela: {error}")))?;
    Ok(ExitCode::SUCCESS)
}

fn list(desk: &Desk, query: Option<&str>, json: bool) -> Result<()> {
    let mut ideas = desk.vault.ideas()?;
    if let Some(query) = query {
        let found = desk.vault.search(query)?;
        let rank = |idea: &Idea| found.iter().position(|one| one.slug == idea.slug);
        ideas.retain(|idea| rank(idea).is_some());
        ideas.sort_by_key(rank);
    }
    let wide = ideas
        .iter()
        .map(|idea| idea.name.chars().count())
        .max()
        .unwrap_or(0);
    let lines = ideas.iter().map(|idea| {
        let version = idea
            .versions
            .first()
            .map_or("-".into(), |version| format!("v{version}"));
        let day = idea.updated.split('T').next().unwrap_or_default();
        format!("{:wide$}  {version:>4}  {day}", idea.name)
    });
    let lines = lines.collect::<Vec<_>>().join("\n");
    let told = report::list(ideas.iter().map(report::idea::brief));
    say(
        json,
        &told,
        if ideas.is_empty() {
            "Nenhuma ideia encontrada."
        } else {
            &lines
        },
    );
    Ok(())
}

fn check(desk: &Desk, place: &Place, json: bool) -> Result<ExitCode> {
    let slug = desk.vault.find(&place.idea)?;
    let version = desk.vault.pick(&slug, place.version)?;
    desk.vault.build(&slug, version)?;
    let issues = desk.vault.check(&slug, version)?;
    let lines: Vec<String> = issues.iter().map(report::blend::issue).collect();
    let told = json!({ "ideia": slug, "versao": version, "avisos": lines });
    let clean = format!("v{version} sem avisos");
    say(
        json,
        &told,
        if lines.is_empty() {
            clean
        } else {
            lines.join("\n")
        }
        .as_str(),
    );
    Ok(if lines.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn named(label: &str) -> PathBuf {
    format!("{}.png", path::split(label).0).into()
}

fn say(json: bool, told: &Value, text: &str) {
    if json {
        println!("{told}")
    } else {
        println!("{text}")
    }
}
