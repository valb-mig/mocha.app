use mocha_core::blend::Blend;
use mocha_core::idea::{Idea, Kind};
use mocha_core::{Result, path};
use serde_json::{Value, json};

use crate::desk::Desk;

use super::board;

pub fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::App => "aplicacao",
        Kind::Piece => "peca unica",
    }
}

pub fn brief(idea: &Idea) -> Value {
    let versions: Vec<String> = idea
        .versions
        .iter()
        .map(|version| format!("v{version}"))
        .collect();
    json!({
        "slug": idea.slug,
        "nome": idea.name,
        "tipo": kind(idea.kind),
        "topicos": idea.topics,
        "versoes": versions,
        "editada": idea.updated,
    })
}

pub fn version(blend: &Blend) -> String {
    let fresh = blend.live().filter(|screen| screen.fresh).count();
    let mut line = format!("- v{}", blend.version);
    if let Some(title) = &blend.title {
        line.push_str(&format!(" · {title}"));
    }
    if let Some(based) = blend.based {
        line.push_str(&format!(" (de v{based})"));
    }
    line.push_str(&format!(": {} telas", blend.live().count()));
    if fresh > 0 {
        line.push_str(&format!(", {fresh} novas"));
    }
    line
}

pub fn page(desk: &Desk, slug: &str) -> Result<String> {
    let vault = &desk.vault;
    let idea = vault.idea(slug)?;
    let blends = vault.blends(slug)?;
    let sketches = vault.sketches(slug)?;
    let open = vault.open_comments(slug)?;
    let sep = std::path::MAIN_SEPARATOR;
    let mut lines = vec![
        format!("# {}", idea.name),
        format!("slug: {slug}"),
        format!("tipo: {}", kind(idea.kind)),
        format!("pasta: {}", desk.abs(&path::idea(slug))),
        format!(
            "quadro de referências: {}{sep}",
            desk.abs(&path::board(slug, ""))
        ),
        format!(
            "imagens do briefing: {}{sep}assets{sep} (caminhos no markdown são relativos a briefing/)",
            desk.abs(&path::briefing(slug))
        ),
    ];
    if blends.is_empty() {
        lines.push("versões: nenhuma".into());
    } else {
        lines.push("versoes:".into());
        lines.extend(blends.iter().map(version));
    }
    if open > 0 {
        lines.push(format!("comentários abertos: {open} (ler_comentarios)"));
    }
    let mut visuals = board::lines(desk, slug, &vault.board(slug)?);
    if !sketches.is_empty() {
        visuals.extend([String::new(), "Imagens do briefing:".into()]);
        visuals.extend(sketches.iter().map(|path| format!("- {}", desk.abs(path))));
    }
    if !visuals.is_empty() {
        lines.extend([
            String::new(),
            "# Referencias visuais (abra e olhe antes de desenhar)".into(),
        ]);
        lines.extend(visuals);
    }
    let briefing = vault.briefing(slug)?;
    let briefing = if briefing.is_empty() {
        "(vazio)".into()
    } else {
        briefing
    };
    lines.extend([String::new(), "# Briefing".into(), String::new(), briefing]);
    Ok(lines.join("\n"))
}
