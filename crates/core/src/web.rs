use crate::Result;

pub struct Image {
    pub name: String,
    pub data: Vec<u8>,
    pub link: Option<String>,
}

pub trait Web: Send + Sync {
    fn image(&self, url: &str, link: Option<&str>) -> Result<Image>;
    fn icons(&self, library: &str, query: &str) -> Result<Vec<String>>;
    fn icon(&self, library: &str, name: &str) -> Result<String>;
}
