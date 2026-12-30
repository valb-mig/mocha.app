use crate::text::pattern;

pattern!(
    LOADED,
    r#"(?i)<script(?-u:\b)[^>]*src\s*=\s*["'](?:\.\./)?interacao\.js["']"#
);

pub const FILE: &str = "interacao.js";

const SOURCES: [&str; 4] = [
    "/* Gerado pelo mocha. SortableJS 1.15.7 e Motion 15.0.4, os dois com licenca MIT. Use pelos atributos data-*. */\n",
    include_str!("pieces/sortable.js"),
    include_str!("pieces/motion.js"),
    include_str!("pieces/pieces.js"),
];

pub fn script() -> String {
    SOURCES.concat()
}

pub fn loaded(html: &str) -> bool {
    LOADED.is_match(html)
}
