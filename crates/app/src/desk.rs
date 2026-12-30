use std::sync::Arc;

use mocha_core::blend::device::Device;
use mocha_core::{Error, Result, Vault, path};
use mocha_infra::chrome::{Chrome, Shot};
use mocha_infra::disk::{self, Disk};
use mocha_infra::web::Net;
use serde_json::Value;
use url::Url;

const INDEX: &str = "index.html";

#[derive(Clone)]
pub struct Desk {
    pub vault: Vault,
    pub disk: Arc<Disk>,
    pub net: Arc<Net>,
    chrome: Chrome,
}

pub struct View {
    pub url: String,
    pub label: String,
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

    pub fn view(&self, idea: &str, version: Option<u32>, file: Option<&str>) -> Result<View> {
        let file = file.unwrap_or(INDEX);
        if path::ext(file) != "html" {
            return Err(Error(format!("só tela ou componente (.html): {file}")));
        }
        let slug = self.vault.find(idea)?;
        let version = self.vault.pick(&slug, version)?;
        let place = path::within(&path::blend(&slug, version), file)?;
        let missing = |_| Error(format!("v{version} não tem {file}"));
        self.vault.read(&slug, version, file).map_err(missing)?;
        let url = Url::from_file_path(self.disk.place(&place));
        let url = url.map_err(|()| Error(format!("caminho sem endereço: {place}")))?;
        Ok(View {
            url: url.into(),
            label: format!("v{version}/{file}"),
        })
    }

    pub fn shot(&self, view: &View, device: Device, full: bool) -> Result<Shot> {
        self.chrome.shot(&view.url, device, full)
    }

    pub fn inspect(&self, view: &View, device: Device) -> Result<Value> {
        self.chrome.inspect(&view.url, device)
    }

    pub fn close(&self) {
        self.chrome.close();
    }
}
