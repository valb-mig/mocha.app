use crate::{Error, Result};

pub const IDEAS: &str = "ideias";
pub const TRASH: &str = ".lixeira";

const IMAGES: [&str; 7] = ["png", "jpg", "jpeg", "webp", "gif", "svg", "avif"];

pub fn join(parts: &[&str]) -> String {
    let segments = parts.iter().flat_map(|part| part.split('/'));
    let kept: Vec<&str> = segments.filter(|s| !matches!(*s, "" | ".")).collect();
    kept.join("/")
}

pub fn within(base: &str, given: &str) -> Result<String> {
    let clean = given.replace('\\', "/");
    let drive = clean
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        && clean.as_bytes().get(1) == Some(&b':');
    if clean.starts_with('/') || drive {
        return Err(Error(format!("caminho absoluto não permitido: {given}")));
    }
    if clean.split('/').any(|segment| segment == "..") {
        return Err(Error(format!("caminho não pode subir de pasta: {given}")));
    }
    let inner = join(&[&clean]);
    if inner.is_empty() {
        return Err(Error::new("caminho vazio"));
    }
    Ok(join(&[base, &inner]))
}

pub fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn split(file: &str) -> (&str, &str) {
    let file = name(file);
    match file.rfind('.') {
        Some(dot) if dot > 0 => (&file[..dot], &file[dot + 1..]),
        _ => (file, ""),
    }
}

pub fn ext(path: &str) -> String {
    split(path).1.to_ascii_lowercase()
}

pub fn is_image(path: &str) -> bool {
    IMAGES.contains(&ext(path).as_str())
}

pub fn idea(slug: &str) -> String {
    join(&[IDEAS, slug])
}

pub fn meta(slug: &str) -> String {
    join(&[IDEAS, slug, "ideia.json"])
}

pub fn briefing(slug: &str) -> String {
    join(&[IDEAS, slug, "briefing"])
}

pub fn topic(slug: &str, title: &str) -> String {
    format!("{}/{title}.md", briefing(slug))
}

pub fn board(slug: &str, folder: &str) -> String {
    join(&[IDEAS, slug, "referencias", folder])
}

pub fn blends(slug: &str) -> String {
    join(&[IDEAS, slug, "blends"])
}

pub fn blend(slug: &str, version: u32) -> String {
    format!("{}/v{version}", blends(slug))
}

pub fn version(name: &str) -> Option<u32> {
    let digits = name.strip_prefix('v')?;
    let plain = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    plain.then(|| digits.parse().ok())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_leaves_the_base() {
        assert_eq!(within("a/b", "c/./d.html").unwrap(), "a/b/c/d.html");
        for bad in ["../x", "a/../../x", "/etc", "C:\\x", "..\\x", "", "."] {
            assert!(within("a", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn versions_and_extensions() {
        assert_eq!(version("v12"), Some(12));
        assert_eq!(version("v"), None);
        assert_eq!(version("v1a"), None);
        assert_eq!(ext("a/b.JPG"), "jpg");
        assert_eq!(ext(".env"), "");
    }
}
