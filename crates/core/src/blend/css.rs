use std::collections::BTreeSet;

use regex::Captures;

use crate::text::pattern;

pattern!(COMMENT, r"(?s)/\*.*?\*/");
pattern!(SELECTOR, r"([^{}]+)\{");
pattern!(CLASS, r"\.(-?[_a-zA-Z][0-9A-Za-z_-]*)");
pattern!(BLOCK, r"\{([^{}]*)\}");
pattern!(PAIR, r"([-0-9A-Za-z_]+)\s*:\s*([^;]+)");
pattern!(
    RAW,
    r"(?i)#[0-9a-f]{3,8}(?-u:\b)|(?-u:\b)(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch)\("
);
pattern!(
    VISUAL,
    r"^(color|background(-[a-z-]+)?|border(-[a-z-]+)?|outline(-[a-z-]+)?|box-shadow|text-shadow|font(-[a-z-]+)?|letter-spacing|line-height|text-(decoration|transform)(-[a-z-]+)?|opacity|fill|stroke(-[a-z-]+)?|filter|backdrop-filter|mix-blend-mode|transition(-[a-z-]+)?|animation(-[a-z-]+)?)$"
);

pub struct Declaration {
    pub prop: String,
    pub value: String,
    pub at: usize,
}

fn uncomment(css: &str) -> String {
    let blank = |found: &Captures| -> String {
        found[0]
            .bytes()
            .map(|b| if b == b'\n' { '\n' } else { ' ' })
            .collect()
    };
    COMMENT.replace_all(css, blank).into_owned()
}

pub fn classes(css: &str) -> BTreeSet<String> {
    let css = uncomment(css);
    let selectors = SELECTOR
        .captures_iter(&css)
        .filter_map(|found| found.get(1));
    let names = selectors.flat_map(|selector| CLASS.captures_iter(selector.as_str()));
    names.map(|name| name[1].to_owned()).collect()
}

pub fn alone(css: &str, offset: usize) -> Vec<(String, usize)> {
    let css = uncomment(css);
    let selectors = SELECTOR
        .captures_iter(&css)
        .filter_map(|found| found.get(1));
    let parts = selectors.flat_map(|found| {
        let mut at = found.start();
        found.as_str().split(',').map(move |part| {
            let start = at + part.len() - part.trim_start().len();
            at += part.len() + 1;
            (part.trim(), start)
        })
    });
    let single = parts.filter_map(|(part, at)| {
        let class = CLASS
            .captures(part)
            .filter(|found| found[0].len() == part.len())?;
        Some((class[1].to_owned(), offset + at))
    });
    single.collect()
}

pub fn declarations(css: &str, offset: usize) -> Vec<Declaration> {
    let css = uncomment(css);
    let blocks = BLOCK.captures_iter(&css).filter_map(|found| found.get(1));
    let found = blocks.flat_map(|block| pairs(block.as_str(), offset + block.start()));
    found.collect()
}

pub fn pairs(body: &str, offset: usize) -> Vec<Declaration> {
    let found = PAIR.captures_iter(body).filter_map(|found| {
        Some(Declaration {
            prop: found[1].to_lowercase(),
            value: found[2].trim().to_owned(),
            at: offset + found.get(0)?.start(),
        })
    });
    found.collect()
}

pub fn raw(value: &str) -> bool {
    RAW.is_match(value)
}

pub fn visual(prop: &str) -> bool {
    let table = prop.starts_with("border-collapse") || prop.starts_with("border-spacing");
    !table && VISUAL.is_match(prop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_come_from_selectors_only() {
        let css = "/* .no { } */ .a:hover, .b--c > i { width: 40.5em; background: url(x.css) }";
        assert_eq!(classes(css).into_iter().collect::<Vec<_>>(), ["a", "b--c"]);
    }

    #[test]
    fn painting_is_told_from_layout() {
        assert!(visual("border-radius") && visual("font") && visual("transition-delay"));
        assert!(!visual("border-collapse") && !visual("gap") && !visual("text-align"));
        assert!(raw("1px solid #abc") && raw("RGBA(0 0 0 / 1)"));
        assert!(!raw("var(--color-bg)") && !raw("url(#gradiente)"));
    }

    #[test]
    fn declarations_keep_their_place() {
        let css = "/* é */ .a { color: red; gap: 1px }";
        let found = declarations(css, 0);
        assert_eq!(&css[found[0].at..found[0].at + 5], "color");
        assert_eq!(
            (found[1].prop.as_str(), found[1].value.as_str()),
            ("gap", "1px")
        );
    }
}
