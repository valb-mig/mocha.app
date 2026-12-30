use std::sync::LazyLock;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mocha_core::web::{Image, Web};
use mocha_core::{Error, Result, blend::icon, path, text};
use percent_encoding::{NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use regex::Regex;
use serde_json::Value;
use ureq::{Agent, ResponseExt};
use url::Url;

const AGENT: &str = concat!(
    "mocha/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/valb-mig/mocha.app)"
);
const ACCEPT: &str = "text/html,image/*;q=0.9,*/*;q=0.8";
const PATIENCE: Duration = Duration::from_secs(20);
const LIMIT: usize = 30 * 1024 * 1024;
const ICONIFY: &str = "https://api.iconify.design";
const TYPES: [(&str, &str); 6] = [
    ("image/jpeg", "jpg"),
    ("image/png", "png"),
    ("image/webp", "webp"),
    ("image/gif", "gif"),
    ("image/svg+xml", "svg"),
    ("image/avif", "avif"),
];
const PREVIEWS: [&str; 6] = [
    "og:image:secure_url",
    "og:image",
    "og:image:url",
    "twitter:image",
    "twitter:image:src",
    "image_src",
];

macro_rules! pattern {
    ($name:ident, $source:expr) => {
        static $name: LazyLock<Regex> =
            LazyLock::new(|| Regex::new($source).expect("valid pattern"));
    };
}

pattern!(TAG, r"(?i)<(meta|link)(?-u:\b)[^>]*>");
pattern!(
    ATTRIBUTE,
    r#"([0-9A-Za-z_:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))"#
);
pattern!(PIN, r"^https://i\.pinimg\.com/[0-9]+x[0-9]*(?:_RS)?/(.+)$");

pub struct Net {
    agent: Agent,
}

struct Reply {
    url: Url,
    kind: String,
    data: Vec<u8>,
}

impl Default for Net {
    fn default() -> Self {
        let config = Agent::config_builder()
            .timeout_global(Some(PATIENCE))
            .user_agent(AGENT);
        Self {
            agent: config.build().into(),
        }
    }
}

impl Web for Net {
    fn image(&self, url: &str, link: Option<&str>) -> Result<Image> {
        let link = link.map(str::to_owned);
        if let Some(inline) = url.strip_prefix("data:") {
            return inlined(inline, link);
        }
        let page = self.fetch(&http(url)?)?;
        let link = link.or_else(|| Some(page.url.to_string()));
        if let Some(ext) = page.ext() {
            return Ok(page.image(&ext, link));
        }
        if !matches!(page.kind.as_str(), "text/html" | "application/xhtml+xml") {
            return Err(Error(format!("não é imagem nem página ({})", page.told())));
        }
        let html = String::from_utf8_lossy(&page.data);
        let none = || Error::new("a página não tem imagem de prévia (og:image)");
        let image = self.fetch(&http(preview(&html, &page.url).ok_or_else(none)?.as_str())?)?;
        let odd = || {
            Error(format!(
                "a imagem de prévia da página não é imagem ({})",
                image.told()
            ))
        };
        let ext = image.ext().ok_or_else(odd)?;
        Ok(image.image(&ext, link))
    }

    fn icons(&self, library: &str, query: &str) -> Result<Vec<String>> {
        if !icon::valid(library) {
            return Err(Error(format!("biblioteca inválida: {library}")));
        }
        let query = utf8_percent_encode(query, NON_ALPHANUMERIC);
        let url = format!("{ICONIFY}/search?query={query}&prefix={library}&limit=32");
        let found: Value = serde_json::from_slice(&self.get(&http(&url)?)?.data)?;
        let names = found["icons"].as_array().into_iter().flatten();
        Ok(names.filter_map(Value::as_str).map(str::to_owned).collect())
    }

    fn icon(&self, library: &str, name: &str) -> Result<String> {
        let reply = self.get(&http(&format!("{ICONIFY}/{library}/{name}.svg"))?)?;
        let svg = String::from_utf8_lossy(&reply.data).trim().to_owned();
        if svg.starts_with("<svg") {
            return Ok(svg);
        }
        Err(Error(format!("ícone não encontrado: {library}:{name}")))
    }
}

impl Net {
    fn get(&self, url: &Url) -> Result<Reply> {
        let failed = |error: ureq::Error| match error {
            ureq::Error::StatusCode(code) => Error(format!("{code} ao baixar {url}")),
            ureq::Error::BodyExceedsLimit(_) => Error::new("arquivo maior que 30 MB"),
            error => Error(format!("{error} ao baixar {url}")),
        };
        let mut reply = self
            .agent
            .get(url.as_str())
            .header("Accept", ACCEPT)
            .call()
            .map_err(failed)?;
        let kind = reply
            .headers()
            .get("content-type")
            .and_then(|kind| kind.to_str().ok());
        let kind = kind
            .unwrap_or_default()
            .split(';')
            .next()
            .unwrap_or_default();
        let kind = kind.trim().to_lowercase();
        let last = Url::parse(&reply.get_uri().to_string()).unwrap_or_else(|_| url.clone());
        let body = reply.body_mut().with_config().limit(LIMIT as u64);
        Ok(Reply {
            url: last,
            kind,
            data: body.read_to_vec().map_err(failed)?,
        })
    }

    fn fetch(&self, url: &Url) -> Result<Reply> {
        let original = original(url).and_then(|url| self.get(&url).ok());
        match original.filter(|reply| reply.ext().is_some()) {
            Some(reply) => Ok(reply),
            None => self.get(url),
        }
    }
}

impl Reply {
    fn told(&self) -> &str {
        if self.kind.is_empty() {
            "tipo desconhecido"
        } else {
            &self.kind
        }
    }

    fn ext(&self) -> Option<String> {
        if let Some(ext) = typed(&self.kind) {
            return Some(ext.to_owned());
        }
        let vague = matches!(self.kind.as_str(), "" | "application/octet-stream");
        (vague && path::is_image(self.url.path())).then(|| path::ext(self.url.path()))
    }

    fn image(&self, ext: &str, link: Option<String>) -> Image {
        let name = percent_decode_str(self.url.path())
            .decode_utf8_lossy()
            .into_owned();
        let base = Some(path::split(&name).0)
            .filter(|base| !base.is_empty())
            .unwrap_or("imagem");
        Image {
            name: format!("{base}.{ext}"),
            data: self.data.clone(),
            link,
        }
    }
}

fn typed(kind: &str) -> Option<&'static str> {
    TYPES
        .iter()
        .find(|(known, _)| *known == kind)
        .map(|(_, ext)| *ext)
}

fn http(url: &str) -> Result<Url> {
    let parsed = Url::parse(url.trim()).map_err(|_| Error(format!("URL inválida: {url}")))?;
    match parsed.scheme() {
        "http" | "https" => Ok(parsed),
        _ => Err(Error(format!("só links http e https: {url}"))),
    }
}

fn original(url: &Url) -> Option<Url> {
    let rest = text::first(&PIN, url.as_str())?;
    Url::parse(&format!("https://i.pinimg.com/originals/{rest}")).ok()
}

fn inlined(given: &str, link: Option<String>) -> Result<Image> {
    let odd = || Error::new("data: sem imagem reconhecida");
    let (head, body) = given.split_once(',').ok_or_else(odd)?;
    let kind = head.split(';').next().unwrap_or_default().to_lowercase();
    let ext = typed(&kind).ok_or_else(odd)?;
    let data = if head.ends_with(";base64") {
        STANDARD.decode(body.trim()).map_err(|_| odd())?
    } else {
        percent_decode_str(body).collect()
    };
    if data.len() > LIMIT {
        return Err(Error::new("imagem maior que 30 MB"));
    }
    Ok(Image {
        name: format!("colada.{ext}"),
        data,
        link,
    })
}

fn preview(html: &str, base: &Url) -> Option<Url> {
    let mut found: Vec<(String, String)> = Vec::new();
    for tag in TAG.captures_iter(html) {
        let read = |wanted: &str| {
            let mut all = ATTRIBUTE.captures_iter(&tag[0]);
            let named = all.find(|given| given[1].eq_ignore_ascii_case(wanted))?;
            let value = named.get(2).or(named.get(3)).or(named.get(4))?;
            Some(text::decode(value.as_str()))
        };
        let (key, value) = if tag[1].eq_ignore_ascii_case("link") {
            let rel = read("rel").unwrap_or_default().to_lowercase();
            let image = rel.split_whitespace().find(|word| *word == "image_src");
            (image.unwrap_or_default().to_owned(), read("href"))
        } else {
            let key = read("property")
                .or_else(|| read("name"))
                .unwrap_or_default();
            (key.to_lowercase(), read("content"))
        };
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            found.push((key, value));
        }
    }
    let mut ranked = PREVIEWS
        .iter()
        .filter_map(|key| found.iter().find(|(name, _)| name == key));
    ranked.find_map(|(_, value)| base.join(value).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_follows_the_order_and_the_base() {
        let base = Url::parse("https://site.com/a/b").unwrap();
        let html = r#"<link rel="image_src" href="/l.png"><meta content='/t.png' name=twitter:image>
<meta content="../og.png?a=1&amp;b=2" property="og:image">"#;
        assert_eq!(
            preview(html, &base).unwrap().as_str(),
            "https://site.com/og.png?a=1&b=2"
        );
        assert!(preview("<p>", &base).is_none());
    }

    #[test]
    fn pins_come_in_the_original_size() {
        let pin = |url: &str| original(&Url::parse(url).unwrap()).map(String::from);
        let big = Some("https://i.pinimg.com/originals/aa/b.jpg".to_owned());
        assert_eq!(pin("https://i.pinimg.com/236x/aa/b.jpg"), big);
        assert_eq!(pin("https://i.pinimg.com/75x75_RS/aa/b.jpg"), big);
        assert_eq!(pin("https://site.com/236x/aa/b.jpg"), None);
    }

    #[test]
    fn only_http_and_known_images() {
        assert!(http("file:///etc/passwd").is_err());
        assert!(http("nada").is_err());
        assert_eq!(
            inlined("image/svg+xml,%3Csvg/%3E", None).unwrap().data,
            b"<svg/>"
        );
        assert_eq!(inlined("image/png;base64,AAE=", None).unwrap().data, [0, 1]);
        assert!(inlined("text/html,oi", None).is_err());
    }
}
