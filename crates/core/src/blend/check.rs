use std::collections::{BTreeMap, BTreeSet};

use crate::text::{self, pattern};

use super::component::styles;
use super::css::{self, Declaration};
use super::pieces;

pattern!(VARIANT, r"(?i)(?-u:\b)data-variante\s*=");
pattern!(SCHEME, r"(?i)color-scheme\s*:");
pattern!(SHEET, r#"(?i)href\s*=\s*["']componentes\.css["']"#);
pattern!(OUTER, r#"(?i)href\s*=\s*["']\.\./componentes\.css["']"#);
pattern!(INLINE, r#"(?i)\sstyle\s*=\s*"([^"]*)""#);
pattern!(PAINT, r#"(?i)\s(fill|stroke|color)\s*=\s*"([^"]*)""#);
pattern!(CLASSES, r#"(?i)\sclass\s*=\s*"([^"]*)""#);
pattern!(
    CONTROL,
    r"(?i)<(button|input|select|textarea|dialog)(?-u:\b)([^>]*)>"
);
pattern!(HIDDEN, r#"(?i)type\s*=\s*["']hidden["']"#);
pattern!(OWN, r#"(?i)class\s*=\s*"([^"]*)""#);
pattern!(BLOCK, r"(?i)<style(?-u:\b)");
pattern!(USE, r"(?i)<mocha-parte(?-u:\b)([^>]*)>");
pattern!(PART, r#"(?i)(?-u:\b)nome\s*=\s*["']([^"']*)["']"#);
pattern!(
    SCRIPT,
    r#"(?i)<script(?-u:\b)[^>]*src\s*=\s*["']([^"']*)["']"#
);
pattern!(
    PIECE,
    r"(?i)\s(data-(?:ordenar|entrada|abre|fecha|avisa|abas|aba|gaveta))(?-u:\b)"
);
pattern!(
    AIM,
    r##"(?i)\s(data-(?:abre|avisa|aba))\s*=\s*["']#([^"']+)["']"##
);
pattern!(ID, r#"(?i)\sid\s*=\s*["']([^"']+)["']"#);
pattern!(TIME, r"(?i)(?:^|[\s,])(\.?[0-9][0-9.]*)(ms|s)(?-u:\b)");
pattern!(ICON, r"var\(\s*(--icon-[a-z0-9-]+)");

const TAG: &str = "no <style> da tela";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Visual,
    Color,
    Class,
    Element,
    Link,
    Component,
    Part,
    Icon,
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub file: String,
    pub line: usize,
    pub kind: Kind,
    pub message: String,
}

pub struct Page<'p> {
    pub file: &'p str,
    pub html: &'p str,
}

pub struct Known {
    pub classes: BTreeSet<String>,
    pub parts: BTreeSet<String>,
    pub icons: BTreeSet<String>,
    pub timed: bool,
    pub strays: BTreeMap<String, String>,
}

impl Page<'_> {
    fn issue(&self, at: usize, kind: Kind, message: impl Into<String>) -> Issue {
        let line = text::line(self.html, at);
        Issue {
            file: self.file.to_owned(),
            line,
            kind,
            message: message.into(),
        }
    }
}

pub fn component(page: &Page, known: &Known) -> Vec<Issue> {
    let mut issues = Vec::new();
    let styles: Vec<_> = styles(page.html)
        .into_iter()
        .filter(|style| style.owned)
        .collect();
    let mut lack = |message: &str| issues.push(page.issue(0, Kind::Component, message));
    if styles.is_empty() {
        lack("sem <style data-componente>: o componente não tem CSS");
    }
    if !VARIANT.is_match(page.html) {
        lack("sem <section data-variante>: a vitrine fica vazia");
    }
    let schemed = styles.iter().any(|style| SCHEME.is_match(style.css));
    if page.file == "componentes/base.html" && !schemed {
        lack(
            "a base não declara color-scheme (dark ou light): barras de rolagem e controles nativos ficam no tema claro",
        );
    }
    for style in styles {
        for Declaration { prop, value, at } in css::declarations(style.css, style.at) {
            if css::raw(&value) {
                let message = format!("cor solta em {prop}: {value}; use var(--color-*)");
                issues.push(page.issue(at, Kind::Color, message));
            }
            if known.timed && brief(&prop, &value) {
                let message = format!("duração solta em {prop}: {value}; use var(--duration-*)");
                issues.push(page.issue(at, Kind::Visual, message));
            }
        }
    }
    issues.extend(wiring(page));
    issues.extend(icons(page, known));
    issues
}

pub fn screen(page: &Page, known: &Known) -> Vec<Issue> {
    let mut issues = layout(page, known);
    issues.extend(parts(page, known, "partes.js"));
    issues.extend(wiring(page));
    issues.extend(icons(page, known));
    issues
}

pub fn part(page: &Page, known: &Known) -> Vec<Issue> {
    let mut issues = layout(page, known);
    issues.retain(|issue| {
        issue.kind != Kind::Link
            && (issue.kind != Kind::Visual || !issue.message.contains("<style>"))
    });
    if !OUTER.is_match(page.html) {
        let message = "a parte não linka ../componentes.css: a vitrine fica sem estilo";
        issues.push(page.issue(0, Kind::Link, message));
    }
    for found in BLOCK.find_iter(page.html) {
        let message = "<style> numa parte não vai junto para a tela: o visual e o arranjo interno moram num componente";
        issues.push(page.issue(found.start(), Kind::Part, message));
    }
    issues.sort_by_key(|issue| issue.line);
    issues.extend(parts(page, known, "../partes.js"));
    issues.extend(icons(page, known));
    issues
}

fn layout(page: &Page, known: &Known) -> Vec<Issue> {
    let html = page.html;
    let mut issues = Vec::new();
    if !SHEET.is_match(html) {
        issues.push(page.issue(0, Kind::Link, "a tela não linka componentes.css"));
    }
    let mut own = BTreeSet::new();
    for style in styles(html) {
        if style.owned {
            let message = "<style data-componente> dentro da tela: mova para componentes/";
            issues.push(page.issue(style.at, Kind::Component, message));
            continue;
        }
        for (class, at) in css::alone(style.css, style.at) {
            if let Some(component) = known.strays.get(&class) {
                let message = format!(
                    ".{class} também é classe do componente {component}, e os dois estilos se misturam: troque um dos nomes"
                );
                issues.push(page.issue(at, Kind::Class, message));
            }
        }
        own.extend(css::classes(style.css));
        let found = css::declarations(style.css, style.at);
        issues.extend(
            found
                .into_iter()
                .filter_map(|given| painted(page, given, TAG)),
        );
    }
    for found in INLINE.captures_iter(html) {
        if let Some(body) = found.get(1) {
            let given = css::pairs(body.as_str(), body.start()).into_iter();
            issues.extend(given.filter_map(|given| painted(page, given, "no style=\"\"")));
        }
    }
    for found in PAINT.captures_iter(html) {
        if css::raw(&found[2]) {
            let message = format!("cor solta em {}=\"{}\"", &found[1], &found[2]);
            issues.push(page.issue(start(&found), Kind::Color, message));
        }
    }
    for found in CLASSES.captures_iter(html) {
        for name in found[1].split_whitespace() {
            if !known.classes.contains(name) && !own.contains(name) {
                let message = format!(".{name} não existe em nenhum componente");
                issues.push(page.issue(start(&found), Kind::Class, message));
            }
        }
    }
    for found in CONTROL
        .captures_iter(html)
        .filter(|found| !HIDDEN.is_match(&found[2]))
    {
        let classes = text::first(&OWN, &found[2]).unwrap_or_default();
        if !classes
            .split_whitespace()
            .any(|name| known.classes.contains(name))
        {
            let message = format!("<{}> sem componente", found[1].to_lowercase());
            issues.push(page.issue(start(&found), Kind::Element, message));
        }
    }
    issues.sort_by_key(|issue| issue.line);
    issues
}

fn painted(page: &Page, given: Declaration, place: &str) -> Option<Issue> {
    let Declaration { prop, value, at } = given;
    if !prop.starts_with("--") && css::visual(&prop) {
        return Some(page.issue(
            at,
            Kind::Visual,
            format!("{prop} {place}: isso é de componente"),
        ));
    }
    let raw = css::raw(&value);
    raw.then(|| page.issue(at, Kind::Color, format!("cor solta em {prop}: {value}")))
}

fn parts(page: &Page, known: &Known, script: &str) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut first = None;
    for found in USE.captures_iter(page.html) {
        first.get_or_insert(start(&found));
        let message = match text::first(&PART, &found[1]).filter(|name| !name.is_empty()) {
            None => "<mocha-parte> sem nome=\"\"".to_owned(),
            Some(name) if known.parts.contains(name) => continue,
            Some(name) => format!("a parte \"{name}\" não existe em partes/"),
        };
        issues.push(page.issue(start(&found), Kind::Part, message));
    }
    let loaded = SCRIPT
        .captures_iter(page.html)
        .any(|found| found[1].eq_ignore_ascii_case(script));
    if let Some(at) = first.filter(|_| !loaded) {
        let message = format!("usa <mocha-parte> mas não carrega {script}");
        issues.push(page.issue(at, Kind::Link, message));
    }
    issues
}

fn brief(prop: &str, value: &str) -> bool {
    let moves = matches!(
        prop,
        "transition" | "transition-duration" | "animation" | "animation-duration"
    );
    let short = |found: regex::Captures| {
        let number: f64 = found[1].parse().unwrap_or(0.0);
        let millis = if found[2].eq_ignore_ascii_case("s") {
            number * 1000.0
        } else {
            number
        };
        millis > 0.0 && millis < 1000.0
    };
    moves && TIME.captures_iter(value).any(short)
}

fn wiring(page: &Page) -> Vec<Issue> {
    let mut issues = Vec::new();
    if let Some(found) = PIECE
        .captures(page.html)
        .filter(|_| !pieces::loaded(page.html))
    {
        let message = format!("usa {} mas não carrega interacao.js", &found[1]);
        issues.push(page.issue(start(&found), Kind::Link, message));
    }
    let ids: BTreeSet<&str> = ID
        .captures_iter(page.html)
        .filter_map(|found| Some(found.get(1)?.as_str()))
        .collect();
    for found in AIM
        .captures_iter(page.html)
        .filter(|found| !ids.contains(&found[2]))
    {
        let message = format!(
            "{}=\"#{}\" aponta para um id que não existe",
            &found[1], &found[2]
        );
        issues.push(page.issue(start(&found), Kind::Link, message));
    }
    issues
}

fn icons(page: &Page, known: &Known) -> Vec<Issue> {
    let used = ICON
        .captures_iter(page.html)
        .filter(|found| !known.icons.contains(&found[1]));
    let told = used.map(|found| {
        let message = format!(
            "{} não existe: adicione o ícone (adicionar_icone)",
            &found[1]
        );
        page.issue(start(&found), Kind::Icon, message)
    });
    told.collect()
}

fn start(found: &regex::Captures) -> usize {
    found.get(0).map_or(0, |whole| whole.start())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> Known {
        let set = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        Known {
            classes: set(&["botao"]),
            parts: set(&["topo"]),
            icons: set(&["--icon-fechar"]),
            timed: true,
            strays: BTreeMap::new(),
        }
    }

    fn told(issues: Vec<Issue>) -> Vec<(usize, Kind)> {
        issues
            .iter()
            .map(|issue| (issue.line, issue.kind))
            .collect()
    }

    #[test]
    fn a_tidy_screen_has_nothing_to_fix() {
        let html = r#"<link rel="stylesheet" href="componentes.css"><script src="partes.js"></script>
<style>.grade { display: grid; border-collapse: collapse; --g: var(--icon-fechar) }</style>
<div class="grade"><button class="botao">Oi</button><input type="hidden"></div>
<mocha-parte nome="topo"></mocha-parte>"#;
        assert!(
            screen(
                &Page {
                    file: "index.html",
                    html
                },
                &known()
            )
            .is_empty()
        );
    }

    #[test]
    fn a_screen_that_paints_is_told_where() {
        let html = r##"<style>
.a { color: red; --x: #fff }
</style>
<p class="b" style="opacity: 1; width: calc(1px)" fill="#000"></p>
<select></select>
<mocha-parte nome="rodape"></mocha-parte> var(--icon-abrir)"##;
        let issues = told(screen(
            &Page {
                file: "index.html",
                html,
            },
            &known(),
        ));
        let expected = [
            (1, Kind::Link),
            (2, Kind::Visual),
            (2, Kind::Color),
            (4, Kind::Visual),
            (4, Kind::Color),
            (4, Kind::Class),
            (5, Kind::Element),
            (6, Kind::Part),
            (6, Kind::Link),
            (6, Kind::Icon),
        ];
        assert_eq!(issues, expected);
    }

    #[test]
    fn a_component_needs_style_variants_and_scheme() {
        let page = Page {
            file: "componentes/base.html",
            html: "<p></p>",
        };
        assert_eq!(component(&page, &known()).len(), 3);
    }
    #[test]
    fn pieces_need_their_script_and_their_target() {
        let html =
            r##"<link href="componentes.css"><button class="botao" data-abre="#menu">a</button>"##;
        let issues = screen(
            &Page {
                file: "index.html",
                html,
            },
            &known(),
        );
        assert_eq!(told(issues), [(1, Kind::Link), (1, Kind::Link)]);
        let html = r##"<link href="componentes.css"><script src="interacao.js"></script>
<button class="botao" data-abre="#menu">a</button><div id="menu" hidden></div>"##;
        assert!(
            screen(
                &Page {
                    file: "index.html",
                    html
                },
                &known()
            )
            .is_empty()
        );
    }

    #[test]
    fn a_name_used_twice_is_told() {
        let mut known = known();
        known.strays.insert("ano".into(), "simulador".into());
        let html = r#"<link href="componentes.css"><style>
.ano { display: grid }
.caixa .ano { gap: 1px }</style>"#;
        let issues = screen(
            &Page {
                file: "index.html",
                html,
            },
            &known,
        );
        assert_eq!(told(issues), [(2, Kind::Class)]);
    }

    #[test]
    fn short_times_come_from_the_tokens() {
        assert!(brief("transition", "opacity 180ms, transform .2s"));
        assert!(!brief("transition", "opacity var(--duration-media)"));
        assert!(!brief("animation", "gira 8s linear infinite"));
        assert!(!brief("animation-delay", "40ms"));
    }
}
