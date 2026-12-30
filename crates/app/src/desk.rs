use std::path::Path;
use std::sync::Arc;

use mocha_core::blend::device::Device;
use mocha_core::blend::drawing;
use mocha_core::{Error, Result, Vault, path};
use mocha_infra::chrome::{Act, Chrome, Film, Play, Shot, Take};
use mocha_infra::disk::{self, Disk};
use mocha_infra::ico::{self, Picture};
use mocha_infra::web::Net;
use serde_json::Value;
use url::Url;

const INDEX: &str = "index.html";
const INK: &str = "currentColor";
const SMALL: [u32; 5] = [128, 64, 48, 32, 16];
const WINDOWS: u32 = 256;

#[derive(Clone)]
pub struct Desk {
    pub vault: Vault,
    pub disk: Arc<Disk>,
    pub net: Arc<Net>,
    pub chrome: Chrome,
}

pub struct View {
    pub url: String,
    pub label: String,
    pub source: String,
    pub drawing: bool,
}

pub struct Icon {
    pub sheet: Shot,
    pub files: Vec<String>,
    pub issues: Vec<String>,
}

impl Desk {
    pub fn open() -> Result<Self> {
        let disk = Arc::new(Disk::new(disk::vault()?));
        Ok(Self {
            vault: Vault::open(disk.clone())?,
            disk,
            net: Arc::default(),
            chrome: Chrome::default(),
        })
    }

    pub fn abs(&self, path: &str) -> String {
        self.disk.place(path).display().to_string()
    }

    pub fn url(&self, path: &Path) -> Option<String> {
        Url::from_file_path(path).ok().map(String::from)
    }

    pub fn view(&self, idea: &str, version: Option<u32>, file: Option<&str>) -> Result<View> {
        let file = file.unwrap_or(INDEX);
        let drawing = path::ext(file) == "svg";
        if !drawing && path::ext(file) != "html" {
            return Err(Error(format!(
                "só tela, componente ou desenho (.html ou .svg): {file}"
            )));
        }
        let slug = self.vault.find(idea)?;
        let version = self.vault.pick(&slug, version)?;
        let place = path::within(&path::blend(&slug, version), file)?;
        let missing = |_| Error(format!("v{version} não tem {file}"));
        let source = self.vault.read(&slug, version, file).map_err(missing)?;
        let lost = || Error(format!("caminho sem endereço: {place}"));
        let url = self.url(&self.disk.place(&place)).ok_or_else(lost)?;
        Ok(View {
            url,
            label: format!("v{version}/{file}"),
            source,
            drawing,
        })
    }

    pub fn shot(&self, view: &View, device: Device, full: bool) -> Result<Shot> {
        if view.drawing {
            return self.chrome.drawing(&view.source, &SMALL, None);
        }
        self.chrome.shot(&view.url, device, full)
    }

    pub fn inspect(&self, view: &View, device: Device) -> Result<Value> {
        self.chrome.inspect(&view.page()?.url, device)
    }

    pub fn film(&self, view: &View, device: Device, take: &Take) -> Result<Film> {
        self.chrome.film(&view.page()?.url, device, take)
    }

    pub fn play(&self, view: &View, device: Device, acts: &[Act]) -> Result<Play> {
        self.chrome.play(&view.page()?.url, device, acts)
    }

    pub fn icon(
        &self,
        idea: &str,
        version: Option<u32>,
        file: &str,
        symbol: Option<&str>,
    ) -> Result<Icon> {
        let slug = self.vault.find(idea)?;
        let version = self.vault.pick(&slug, version)?;
        let read = |file: &str| {
            let missing = |_| Error(format!("v{version} não tem {file}"));
            self.vault.read(&slug, version, file).map_err(missing)
        };
        let svg = read(file)?;
        let symbol = symbol.map(read).transpose()?;
        if symbol.as_ref().is_some_and(|symbol| !symbol.contains(INK)) {
            return Err(Error::new(
                "o símbolo precisa ser pintado com currentColor, uma cor só",
            ));
        }
        let mut issues = drawing::icon(&svg);
        for issue in symbol.iter().flat_map(|symbol| drawing::icon(symbol)) {
            issues.push(format!("símbolo: {issue}"));
        }
        let sheet = self.chrome.drawing(&svg, &SMALL, symbol.as_deref())?;
        let drawn = self.chrome.raster(&svg)?;
        let small = drawn.iter().filter(|(size, _)| *size <= WINDOWS);
        let small: Vec<Picture> = small
            .map(|(size, png)| Picture { size: *size, png })
            .collect();
        let mut made = vec![
            ("icon.svg".to_owned(), svg.into_bytes()),
            ("icon.ico".into(), ico::pack(&small)),
        ];
        for (name, color) in [("black.svg", "#000"), ("white.svg", "#fff")] {
            let painted = symbol
                .iter()
                .map(|symbol| symbol.replace(INK, color).into_bytes());
            made.extend(painted.map(|data| (name.to_owned(), data)));
        }
        made.extend(
            drawn
                .into_iter()
                .map(|(size, png)| (format!("icon-{size}.png"), png)),
        );
        let keep = |(name, data): (String, Vec<u8>)| {
            let path = self
                .vault
                .attach(&slug, version, &format!("icone/{name}"), &data)?;
            Ok(self.abs(&path))
        };
        Ok(Icon {
            sheet,
            files: made.into_iter().map(keep).collect::<Result<_>>()?,
            issues,
        })
    }

    pub fn close(&self) {
        self.chrome.close();
    }
}

impl View {
    fn page(&self) -> Result<&Self> {
        if self.drawing {
            return Err(Error::new("isto é um desenho: use ver_tela"));
        }
        Ok(self)
    }
}
