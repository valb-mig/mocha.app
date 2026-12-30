use crate::text::{self, pattern};

pattern!(
    VIEW,
    r#"(?is)<svg(?-u:\b)[^>]*(?-u:\b)viewBox\s*=\s*["']([^"']*)["']"#
);
pattern!(LETTERS, r"(?i)<text(?-u:\b)");
pattern!(PHOTO, r"(?i)<(image|foreignObject)(?-u:\b)");
pattern!(
    OUTSIDE,
    r#"(?i)(href\s*=\s*["']https?:|url\(\s*["']?https?:)"#
);
pattern!(SCRIPT, r"(?i)<script(?-u:\b)");

const HEAVY: usize = 60_000;

pub fn check(svg: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let mut found = |wrong: bool, message: &str| {
        if wrong {
            issues.push(message.to_owned());
        }
    };
    found(
        side(svg).is_none(),
        "sem viewBox: não escala, corta ou fica no tamanho errado",
    );
    found(
        LETTERS.is_match(svg),
        "tem <text>: a letra muda onde a fonte não existe; converta em <path>",
    );
    found(
        PHOTO.is_match(svg),
        "tem imagem ou HTML dentro: use só formas",
    );
    found(
        OUTSIDE.is_match(svg),
        "busca algo na internet: deixe tudo dentro do arquivo",
    );
    found(
        SCRIPT.is_match(svg),
        "tem <script>: não roda quando o SVG é usado como imagem",
    );
    found(svg.len() > HEAVY, "passa de 60 KB: simplifique as curvas");
    issues
}

pub fn icon(svg: &str) -> Vec<String> {
    let mut issues = check(svg);
    if side(svg).is_some_and(|(width, height)| (width - height).abs() > f64::EPSILON) {
        issues.push("o viewBox não é quadrado: o ícone sai com faixas vazias".into());
    }
    issues
}

fn side(svg: &str) -> Option<(f64, f64)> {
    let view = text::first(&VIEW, svg)?;
    let numbers: Vec<f64> = view
        .split([' ', ',', '\n'])
        .filter_map(|number| number.parse().ok())
        .collect();
    match numbers[..] {
        [_, _, width, height] => Some((width, height)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_is_square_and_stands_alone() {
        assert!(icon(r#"<svg viewBox="0 0 24 24"><path d="M0 0h2"/></svg>"#).is_empty());
        assert_eq!(icon(r#"<svg viewBox="0,0,24,12"/>"#).len(), 1);
        let bad = r#"<svg width="9"><text>a</text><image href="https://a.b/c.png"/></svg>"#;
        assert_eq!(icon(bad).len(), 4);
    }
}
