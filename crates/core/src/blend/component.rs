use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::path;
use crate::text::{self, pattern};

use super::css;

pattern!(STYLE, r"(?is)<style(?-u:\b)([^>]*)>(.*?)</style>");
pattern!(OWNED, r"(?i)(?-u:\b)data-componente(?-u:\b)");
pattern!(TITLE, r"(?i)<title[^>]*>([^<]*)</title>");
pattern!(
    ABOUT,
    r#"(?i)(<meta(?-u:\b)[^>]*name\s*=\s*["']description["'][^>]*>)"#
);
pattern!(CONTENT, r#"(?i)content\s*=\s*"([^"]*)""#);
pattern!(VARIANT, r#"(?i)(?-u:\b)data-variante\s*=\s*"([^"]*)""#);

const BASE: &str = "base.html";
const HEAD: &str = "/* Gerado pelo mocha a partir de componentes/*.html. Edite os componentes, nao este arquivo. */\n\n";
const SHOWCASE: &str = include_str!("showcase.css");

pub struct Component {
    pub file: String,
    pub name: String,
    pub about: String,
    pub classes: BTreeSet<String>,
    pub variants: Vec<String>,
    pub css: String,
}

pub struct Style<'h> {
    pub owned: bool,
    pub css: &'h str,
    pub at: usize,
}

pub fn styles(html: &str) -> Vec<Style<'_>> {
    let found = STYLE.captures_iter(html).filter_map(|found| {
        let (attributes, css) = (found.get(1)?, found.get(2)?);
        let owned = OWNED.is_match(attributes.as_str());
        Some(Style {
            owned,
            css: css.as_str(),
            at: css.start(),
        })
    });
    found.collect()
}

pub fn title(html: &str) -> Option<String> {
    let title = text::first(&TITLE, html)?.trim();
    (!title.is_empty()).then(|| text::decode(title))
}

pub fn about(html: &str) -> String {
    let meta = text::first(&ABOUT, html).unwrap_or_default();
    text::decode(text::first(&CONTENT, meta).unwrap_or_default())
}

pub fn parse(file: &str, html: &str) -> Component {
    let owned = styles(html).into_iter().filter(|style| style.owned);
    let css = owned
        .map(|style| dedent(style.css))
        .collect::<Vec<_>>()
        .join("\n\n");
    Component {
        file: file.to_owned(),
        name: title(html).unwrap_or_else(|| path::split(file).0.to_owned()),
        about: about(html),
        classes: css::classes(&css),
        variants: VARIANT
            .captures_iter(html)
            .map(|found| text::decode(&found[1]))
            .collect(),
        css,
    }
}

fn dedent(css: &str) -> String {
    let lead = css.len() - css.trim_start().len();
    let start = css[..lead].rfind('\n').map_or(0, |at| at + 1);
    let lines: Vec<&str> = css[start..].trim_end().split('\n').collect();
    let blank = |line: &&&str| !line.trim().is_empty();
    let indent = lines
        .iter()
        .filter(blank)
        .map(|line| line.len() - line.trim_start().len())
        .min();
    let cut = |line: &&str| {
        line.get(indent.unwrap_or(0)..)
            .unwrap_or_default()
            .to_owned()
    };
    lines.iter().map(cut).collect::<Vec<_>>().join("\n")
}

impl Component {
    pub fn strays(&self) -> impl Iterator<Item = &String> {
        let root = path::split(&self.file).0;
        self.classes.iter().filter(move |class| {
            let rest = class.strip_prefix(root);
            !rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(['-', '_']))
        })
    }
}

pub fn order(a: &str, b: &str) -> Ordering {
    (b == BASE)
        .cmp(&(a == BASE))
        .then_with(|| text::compare(a, b))
}

pub fn sheet(components: &[Component]) -> String {
    let mut out = HEAD.to_owned();
    for part in components {
        out.push_str(&format!(
            "/* {} (componentes/{}) */\n{}\n\n",
            part.name, part.file, part.css
        ));
    }
    out.push_str(SHOWCASE);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUTTON: &str = r#"<title>Bot&#227;o</title>
<meta name="description" content="A&ccedil;ão &amp; mais">
<style data-componente>

    .botao { gap: 1px; }
      .botao--a { gap: 2px; }
</style>
<section data-variante="Primário"></section>"#;

    #[test]
    fn a_component_is_read_from_its_page() {
        let button = parse("botao.html", BUTTON);
        assert_eq!(button.name, "Botão");
        assert_eq!(button.about, "A&ccedil;ão & mais");
        assert_eq!(
            button.css,
            ".botao { gap: 1px; }\n  .botao--a { gap: 2px; }"
        );
        assert_eq!(button.variants, ["Primário"]);
        assert_eq!(parse("x.html", "").name, "x");
    }

    #[test]
    fn base_comes_first() {
        let mut files = ["botao.html", "alerta.html", "base.html"];
        files.sort_by(|a, b| order(a, b));
        assert_eq!(files, ["base.html", "alerta.html", "botao.html"]);
    }
}
