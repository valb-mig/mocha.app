use std::collections::BTreeSet;

use crate::text::pattern;

use super::component::{Component, styles};
use super::tokens::{Tokens, var};

pattern!(CLASSES, r#"(?i)\sclass\s*=\s*"([^"]*)""#);
pattern!(COLOR, r"var\(\s*(--color-[a-z0-9-]+)");

#[derive(Clone, Debug, Default)]
pub struct Usage {
    pub colors: Vec<(String, String)>,
    pub components: Vec<(String, usize)>,
}

pub fn read(html: &str, components: &[Component], tokens: &Tokens) -> Usage {
    let marks: Vec<BTreeSet<&str>> = CLASSES
        .captures_iter(html)
        .filter_map(|found| Some(found.get(1)?.as_str().split_whitespace().collect()))
        .collect();
    let mut css: String = styles(html).iter().map(|style| style.css).collect();
    css.push_str(html);
    let mut used = Vec::new();
    for component in components {
        let root = path_name(&component.file);
        let whole = |mark: &&BTreeSet<&str>| mark.contains(root);
        let named = |class: &&String| {
            let rest = class.strip_prefix(root);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(['-', '_']))
        };
        let classes = component.classes.iter();
        let mut own: BTreeSet<&str> = classes.clone().filter(named).map(String::as_str).collect();
        if own.is_empty() {
            own = classes.map(String::as_str).collect();
        }
        let any = |mark: &&BTreeSet<&str>| mark.iter().any(|name| own.contains(name));
        let count = marks.iter().filter(whole).count();
        let touched = marks.iter().any(|mark| any(&mark));
        if touched {
            used.push((component.name.clone(), count.max(1)));
        }
        if touched || component.file == "base.html" {
            css.push_str(&component.css);
        }
    }
    used.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let named: BTreeSet<&str> = COLOR
        .captures_iter(&css)
        .filter_map(|found| Some(found.get(1)?.as_str()))
        .collect();
    let colors = tokens
        .colors
        .iter()
        .map(|color| (var("color", &color.name), color.value.clone()));
    let colors = colors
        .filter(|(name, _)| named.contains(name.as_str()))
        .collect();
    Usage {
        colors,
        components: used,
    }
}

fn path_name(file: &str) -> &str {
    crate::path::split(file).0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blend::component::parse;

    #[test]
    fn a_screen_shows_only_what_it_uses() {
        let page = |name: &str, color: &str| {
            let css = format!(".{name} {{ color: var(--color-{color}) }}");
            parse(
                &format!("{name}.html"),
                &format!("<title>{name}</title><style data-componente>{css}</style>"),
            )
        };
        let components = [
            page("base", "fundo"),
            page("botao", "acao"),
            page("menu", "linha"),
        ];
        let colors = r##"{"colors":[{"name":"acao","value":"#1"},{"name":"linha","value":"#2"},{"name":"fundo","value":"#3"}]}"##;
        let tokens: Tokens = serde_json::from_str(colors).unwrap();
        let html = r#"<a class="botao grande">a</a><a class="botao">b</a>"#;
        let usage = read(html, &components, &tokens);
        assert_eq!(usage.components, [("botao".to_owned(), 2)]);
        let names: Vec<&str> = usage.colors.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["--color-acao", "--color-fundo"]);
    }
}
