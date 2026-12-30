use mocha_core::blend::check::Issue;
use mocha_core::blend::comment::{Comment, Element, Target};
use mocha_core::blend::component::Component;
use mocha_core::blend::part::Part;
use mocha_core::blend::{Blend, Screen, Status, screen};
use mocha_core::{Result, path};
use serde_json::{Value, json};

use crate::desk::Desk;

use super::{list, merge, put};

const BUILT: [&str; 8] = [
    "tokens.json",
    "tokens.css",
    "componentes.css",
    "partes.js",
    "interacao.js",
    "notas.md",
    "blend.json",
    "comentarios.json",
];

pub fn screens(blend: &Blend) -> Value {
    let groups = screen::groups(blend.live()).into_iter().map(
        |group| json!({ "grupo": group.name, "telas": list(group.screens.into_iter().map(entry)) }),
    );
    let mut told = json!({ "telas": list(groups) });
    let discarded: Vec<&str> = blend
        .discarded()
        .map(|screen| screen.file.as_str())
        .collect();
    put(
        &mut told,
        "descartadas",
        (!discarded.is_empty()).then_some(discarded),
    );
    told
}

fn entry(screen: &Screen) -> Value {
    let mut told = json!({ "arquivo": screen.file, "nome": screen.label });
    let status = screen.status.map(|status| match status {
        Status::Chosen => "escolhida",
        Status::Discarded => "descartada",
    });
    put(&mut told, "estado", status);
    put(&mut told, "nova", screen.fresh.then_some(true));
    told
}

pub fn head(desk: &Desk, blend: &Blend) -> Value {
    let mut told = json!({ "versao": blend.version });
    put(&mut told, "titulo", blend.title.as_deref());
    put(&mut told, "pasta", Some(desk.abs(&blend.path)));
    put(&mut told, "criado", Some(blend.created.as_str()));
    put(&mut told, "baseadoEm", blend.based);
    merge(&mut told, screens(blend));
    told
}

pub fn component(component: &Component, detailed: bool) -> Value {
    let mut told = json!({
        "arquivo": format!("componentes/{}", component.file),
        "nome": component.name,
        "descricao": component.about,
    });
    if detailed {
        merge(
            &mut told,
            json!({ "classes": component.classes, "variantes": component.variants }),
        );
    }
    told
}

fn part(part: &Part) -> Value {
    json!({
        "arquivo": format!("partes/{}", part.file),
        "nome": part.name,
        "titulo": part.title,
        "descricao": part.about,
        "parametros": part.params,
    })
}

pub fn issue(issue: &Issue) -> String {
    format!("{}:{} {}", issue.file, issue.line, issue.message)
}

pub fn map(desk: &Desk, slug: &str, version: u32, files: &[String], all: bool) -> Result<Value> {
    let vault = &desk.vault;
    let blend = vault.blend(slug, version)?;
    let tokens = vault.tokens(slug, version)?;
    let components = vault.components(slug, version)?;
    let parts = vault.parts(slug, version)?;
    let icons = vault.icons(slug, version)?;
    let issues = vault.check(slug, version)?;
    let open = vault
        .comments(slug, version)
        .iter()
        .filter(|comment| comment.open())
        .count();

    let pieces = components
        .iter()
        .map(|component| format!("componentes/{}", component.file));
    let pieces: Vec<String> = pieces
        .chain(parts.iter().map(|part| format!("partes/{}", part.file)))
        .collect();
    let live = blend.live().map(|screen| screen.file.clone());
    let wanted: Vec<String> = if all {
        live.chain(pieces.iter().cloned()).collect()
    } else {
        files.to_vec()
    };

    let mut told = head(desk, &blend);
    let detailed = |found: &Component| wanted.contains(&format!("componentes/{}", found.file));
    let drawn: Vec<String> = icons.iter().map(|icon| icon.var()).collect();
    let mut others = vault.files(slug, version)?;
    others.retain(|file| {
        !BUILT.contains(&file.as_str())
            && !pieces.contains(file)
            && !blend.screens.iter().any(|screen| screen.file == *file)
            && !icons
                .iter()
                .any(|icon| format!("icones/{}", icon.file) == *file)
    });
    merge(
        &mut told,
        json!({
            "notas": vault.blend_notes(slug, version),
            "tokens": tokens,
            "componentes": list(components.iter().map(|found| component(found, detailed(found)))),
            "partes": list(parts.iter().map(part)),
            "icones": { "biblioteca": tokens.icons, "variaveis": drawn },
            "avisos": issues.iter().map(issue).collect::<Vec<_>>(),
            "comentarios_abertos": open,
            "outros_arquivos": others,
        }),
    );
    let html = wanted
        .iter()
        .map(|file| match vault.read(slug, version, file) {
            Ok(html) => json!({ "arquivo": file, "html": html }),
            Err(_) => json!({ "arquivo": file, "erro": "não existe nesta versão" }),
        });
    put(&mut told, "html", (!wanted.is_empty()).then(|| list(html)));
    Ok(told)
}

pub fn comment(desk: &Desk, blend: &Blend, comment: &Comment) -> Value {
    let known = blend
        .screens
        .iter()
        .find(|screen| screen.file == comment.screen);
    let title = known.map_or(&comment.screen, |screen| &screen.title);
    let place = desk.abs(&path::join(&[&blend.path, &comment.screen]));
    let (width, _) = comment.device.size();
    let mut told = json!({
        "id": comment.id,
        "versao": blend.version,
        "tela": { "arquivo": comment.screen, "titulo": title, "caminho": place },
        "dispositivo": format!("{} ({width}px de largura)", comment.device.name()),
        "area": comment.area,
    });
    put(&mut told, "onde", comment.target.as_ref().map(target));
    merge(
        &mut told,
        json!({ "comentario": comment.text, "criado": comment.created_at }),
    );
    put(&mut told, "resolvido", comment.resolved_at.as_deref());
    put(
        &mut told,
        "resposta",
        comment.answer.as_deref().filter(|_| !comment.open()),
    );
    told
}

fn target(target: &Target) -> Value {
    let mut told = json!({ "seletor": target.selector });
    put(
        &mut told,
        "texto",
        Some(target.text.as_str()).filter(|text| !text.is_empty()),
    );
    let elements: Vec<String> = target.elements.iter().map(element).collect();
    put(
        &mut told,
        "elementos",
        (!elements.is_empty()).then_some(elements),
    );
    told
}

fn element(element: &Element) -> String {
    let mut told = element.tag.clone();
    for class in &element.classes {
        told.push_str(&format!(".{class}"));
    }
    if !element.text.is_empty() {
        told.push_str(&format!(" \"{}\"", element.text));
    }
    told
}
