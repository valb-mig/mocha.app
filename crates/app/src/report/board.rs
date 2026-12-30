use mocha_core::board::Reference;
use mocha_core::path;
use serde_json::{Value, json};

use crate::desk::Desk;

use super::put;

pub fn image(desk: &Desk, reference: &Reference) -> Value {
    let mut told = json!({ "arquivo": desk.abs(&reference.path) });
    put(&mut told, "nota", reference.note.as_deref());
    put(&mut told, "link", reference.link.as_deref());
    told
}

pub fn lines(desk: &Desk, slug: &str, board: &[Reference]) -> Vec<String> {
    let mut lines = Vec::new();
    let groups: Vec<&[Reference]> = board.chunk_by(|a, b| a.folder == b.folder).collect();
    for group in &groups {
        let folder = &group[0].folder;
        let head = if !folder.is_empty() {
            let place = desk.abs(&path::board(slug, folder));
            format!(
                "Pasta \"{folder}\" ({}), {place}{}:",
                group.len(),
                std::path::MAIN_SEPARATOR
            )
        } else if groups.len() > 1 {
            "Fora de pasta:".into()
        } else {
            "Quadro:".into()
        };
        lines.extend([String::new(), head]);
        lines.extend(group.iter().map(|reference| line(desk, reference)));
    }
    lines
}

fn line(desk: &Desk, reference: &Reference) -> String {
    let mut line = format!("- {}", desk.abs(&reference.path));
    if let Some(note) = &reference.note {
        line.push_str(": ");
        line.push_str(&note.split_whitespace().collect::<Vec<_>>().join(" "));
    }
    if let Some(link) = &reference.link {
        line.push_str(&format!(" (de {link})"));
    }
    line
}
