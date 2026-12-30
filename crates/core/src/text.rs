use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::LazyLock;

use icu_collator::options::CollatorOptions;
use icu_collator::{Collator, CollatorBorrowed};
use icu_normalizer::DecomposingNormalizerBorrowed;
use regex::{Captures, Regex};

macro_rules! pattern {
    ($name:ident, $source:expr) => {
        static $name: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new($source).expect("valid pattern"));
    };
}
pub(crate) use pattern;

static ORDER: LazyLock<CollatorBorrowed<'static>> = LazyLock::new(|| {
    Collator::try_new(Default::default(), CollatorOptions::default()).expect("root collation")
});

pattern!(NUMERIC, r"(?i)&#(x[0-9a-f]+|[0-9]+);");

pub fn compare(a: &str, b: &str) -> Ordering {
    ORDER.compare(a, b)
}

pub fn unaccent(text: &str) -> String {
    let split = DecomposingNormalizerBorrowed::new_nfd().normalize(text);
    split
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect()
}

pub fn fold(text: &str) -> String {
    unaccent(text).to_lowercase().trim().to_owned()
}

pub fn dashed(text: &str) -> String {
    let words = text.split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit());
    words
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

pub fn slug(text: &str) -> Option<String> {
    let mut slug = dashed(&fold(text));
    slug.truncate(60);
    let slug = slug.trim_end_matches('-');
    (!slug.is_empty()).then(|| slug.to_owned())
}

pub fn file(text: &str) -> String {
    let bare = |c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c);
    let spaced = text.replace(bare, " ");
    let words = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let edges = |c: char| c == '.' || c == ' ';
    let name: String = words.trim_matches(edges).chars().take(120).collect();
    if name.is_empty() {
        "Sem título".into()
    } else {
        name
    }
}

pub fn unique(base: &str, taken: &HashSet<String>, sep: &str) -> String {
    if !taken.contains(base) {
        return base.to_owned();
    }
    let mut tries = (2..).map(|n| format!("{base}{sep}{n}"));
    tries.find(|name| !taken.contains(name)).unwrap_or_default()
}

pub fn unique_file(file: &str, taken: &HashSet<String>) -> String {
    let (base, ext) = crate::path::split(file);
    let mut tries = (2..).map(|n| format!("{base}-{n}.{ext}"));
    if taken.contains(file) {
        return tries.find(|name| !taken.contains(name)).unwrap_or_default();
    }
    file.to_owned()
}

pub fn decode(text: &str) -> String {
    let numeric = |found: &Captures| {
        let digits = &found[1];
        let code = match digits.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16),
            None => digits.parse(),
        };
        let decoded = code.ok().and_then(char::from_u32);
        decoded.map_or_else(|| found[0].to_owned(), String::from)
    };
    NUMERIC
        .replace_all(text, numeric)
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' | '<' | '>' | '"' | '\'' => out.push_str(&format!("&#{};", c as u32)),
            _ => out.push(c),
        }
    }
    out
}

pub fn line(text: &str, at: usize) -> usize {
    text.as_bytes()[..at]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

pub fn first<'t>(pattern: &Regex, text: &'t str) -> Option<&'t str> {
    Some(pattern.captures(text)?.get(1)?.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_slugs_and_files() {
        assert_eq!(
            slug("Aço.personal — Técnica").as_deref(),
            Some("aco-personal-tecnica")
        );
        assert_eq!(slug("!!!"), None);
        assert_eq!(file("  a/b: \"c\"... "), "a b c");
        assert_eq!(file("///"), "Sem título");
    }

    #[test]
    fn taken_names_get_a_number() {
        let taken = HashSet::from(["a".to_owned(), "a-2".into(), "f.png".into()]);
        assert_eq!(unique("a", &taken, "-"), "a-3");
        assert_eq!(unique_file("f.png", &taken), "f-2.png");
        assert_eq!(unique_file("g.png", &taken), "g.png");
    }

    #[test]
    fn entities_are_decoded_once() {
        assert_eq!(decode("a &amp;lt; &#x41;&#66; &quot;"), "a &lt; AB \"");
    }

    #[test]
    fn order_is_the_one_people_expect() {
        let mut names = ["b.html", "a.html", "Á.html", "a-b.html"];
        names.sort_by(|a, b| compare(a, b));
        assert_eq!(names, ["a-b.html", "a.html", "Á.html", "b.html"]);
    }
}
