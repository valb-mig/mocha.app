use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::text::{self, pattern};
use crate::{Error, Result};

use super::icon::{self, Icon};

pattern!(CAMEL, r"([a-z0-9])([A-Z])");
pattern!(PLAIN, r"^[0-9A-Za-z_-]+$");

const HEAD: &str =
    "/* Gerado pelo mocha a partir de tokens.json. Edite o json, nao este arquivo. */\n";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Color {
    pub name: String,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Google,
    Local,
    System,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Font {
    pub name: String,
    pub family: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Size {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tokens {
    pub colors: Vec<Color>,
    pub fonts: Vec<Font>,
    pub radii: Vec<Size>,
    pub spacing: Vec<Size>,
    pub shadows: Vec<Size>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub durations: Vec<Size>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub easings: Vec<Size>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icons: Option<String>,
}

impl Tokens {
    pub fn check(self) -> Result<Self> {
        let sizes = self.radii.iter().chain(&self.spacing).chain(&self.shadows);
        let sizes = sizes.chain(&self.durations).chain(&self.easings);
        let pairs = sizes.map(|size| (&size.name, &size.value));
        let colors = self.colors.iter().map(|color| (&color.name, &color.value));
        let fonts = self.fonts.iter().map(|font| (&font.name, &font.family));
        if pairs
            .chain(colors)
            .chain(fonts)
            .any(|(name, value)| name.is_empty() || value.is_empty())
        {
            return Err(Error::new(
                "tokens.json inválido: token sem nome ou sem valor",
            ));
        }
        match &self.icons {
            Some(library) if !icon::valid(library) => Err(Error(format!(
                "tokens.json inválido: biblioteca de ícones \"{library}\""
            ))),
            _ => Ok(self),
        }
    }

    pub fn css(&self, icons: &[Icon]) -> String {
        let google = |font: &&Font| font.source.unwrap_or_default() == Source::Google;
        let mut out = HEAD.to_owned();
        for font in self.fonts.iter().filter(google) {
            out.push_str(&format!("@import url(\"{}\");\n", font.url()));
        }
        if self.fonts.iter().any(|font| google(&font)) {
            out.push('\n');
        }
        out.push_str(":root {\n");
        let sizes = |prefix, sizes: &[Size]| -> Vec<(String, String)> {
            sizes
                .iter()
                .map(|size| (var(prefix, &size.name), size.value.clone()))
                .collect()
        };
        let colors = self
            .colors
            .iter()
            .map(|color| (var("color", &color.name), color.value.clone()));
        let fonts = self
            .fonts
            .iter()
            .map(|font| (var("font", &font.name), font.stack()));
        let drawn = icons.iter().map(|icon| (icon.var(), icon.url()));
        let library = self.icons.as_ref().map(|library| format!(" ({library})"));
        block(&mut out, "cores", colors.collect());
        block(&mut out, "fontes", fonts.collect());
        block(&mut out, "raios", sizes("radius", &self.radii));
        block(&mut out, "espacos", sizes("space", &self.spacing));
        block(&mut out, "sombras", sizes("shadow", &self.shadows));
        block(&mut out, "duracoes", sizes("duration", &self.durations));
        block(&mut out, "curvas", sizes("ease", &self.easings));
        block(
            &mut out,
            &format!("icones{}", library.unwrap_or_default()),
            drawn.collect(),
        );
        out.push_str("}\n");
        out
    }
}

impl Font {
    fn stack(&self) -> String {
        let family = if PLAIN.is_match(&self.family) {
            self.family.clone()
        } else {
            format!("\"{}\"", self.family)
        };
        match self
            .fallback
            .as_deref()
            .filter(|fallback| !fallback.is_empty())
        {
            Some(fallback) => format!("{family}, {fallback}"),
            None => family,
        }
    }

    fn url(&self) -> String {
        let family = self.family.split_whitespace().collect::<Vec<_>>().join("+");
        let weights: BTreeSet<i64> = self.weights.iter().flatten().copied().collect();
        let weights: Vec<String> = weights.iter().map(i64::to_string).collect();
        let spec = if weights.is_empty() {
            family
        } else {
            format!("{family}:wght@{}", weights.join(";"))
        };
        format!("https://fonts.googleapis.com/css2?family={spec}&display=swap")
    }
}

fn block(out: &mut String, title: &str, entries: Vec<(String, String)>) {
    if entries.is_empty() {
        return;
    }
    out.push_str(&format!("  /* {title} */\n"));
    for (name, value) in entries {
        out.push_str(&format!("  {name}: {value};\n"));
    }
}

pub fn var(prefix: &str, name: &str) -> String {
    let bare = text::unaccent(name);
    let split = CAMEL.replace_all(bare.trim(), "$1-$2").to_lowercase();
    let key = text::dashed(&split);
    let key = if key.is_empty() { "x" } else { &key };
    format!("--{prefix}-{key}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_variables() {
        assert_eq!(var("color", "onPrimary"), "--color-on-primary");
        assert_eq!(var("icon", "Ação rápida"), "--icon-acao-rapida");
        assert_eq!(var("space", "?"), "--space-x");
    }

    #[test]
    fn a_library_must_be_a_prefix() {
        let tokens = |icons: &str| Tokens {
            icons: Some(icons.into()),
            ..Tokens::default()
        };
        assert!(tokens("mdi").check().is_ok());
        assert!(tokens("MDI icons").check().is_err());
    }
}
