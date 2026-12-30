use serde_json::{Map, Value};

use crate::Result;
use crate::path;
use crate::text::{self, pattern};

use super::component;

pattern!(BODY, r"(?is)<body(?-u:\b)[^>]*>(.*?)</body>");
pattern!(SCRIPT, r"(?is)<script(?-u:\b).*?</script>");
pattern!(PARAM, r"\{\{\s*([0-9A-Za-z_-]+)\s*\}\}");

const RUNTIME: &str = include_str!("parts.js");

pub struct Part {
    pub file: String,
    pub name: String,
    pub title: String,
    pub about: String,
    pub params: Vec<String>,
    pub body: String,
}

pub fn parse(file: &str, html: &str) -> Part {
    let inner = text::first(&BODY, html).unwrap_or(html);
    let body = SCRIPT.replace_all(inner, "").trim().to_owned();
    let mut params = Vec::new();
    for found in PARAM.captures_iter(&body) {
        let param = found[1].to_owned();
        if !params.contains(&param) {
            params.push(param);
        }
    }
    let name = path::split(file).0.to_owned();
    Part {
        file: file.to_owned(),
        title: component::title(html).unwrap_or_else(|| name.clone()),
        about: component::about(html),
        name,
        params,
        body,
    }
}

pub fn script(parts: &[Part]) -> Result<String> {
    let pairs = parts
        .iter()
        .map(|part| (part.name.clone(), Value::from(part.body.as_str())));
    let bodies = serde_json::to_string_pretty(&pairs.collect::<Map<_, _>>())?;
    Ok(RUNTIME.replacen("{{partes}}", &bodies, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_keeps_only_its_body() {
        let html = "<title>Status</title><body><script src=x></script>\n<p>{{hora}} {{ hora }} {{dia}}</p></body>";
        let part = parse("status.html", html);
        assert_eq!(part.body, "<p>{{hora}} {{ hora }} {{dia}}</p>");
        assert_eq!(part.params, ["hora", "dia"]);
        let script = script(&[part]).unwrap();
        assert!(script.contains("const partes = {\n  \"status\": \"<p>{{hora}}"));
    }
}
