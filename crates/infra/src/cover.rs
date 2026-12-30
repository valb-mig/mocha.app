use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use image::ImageFormat;
use image::codecs::jpeg::JpegEncoder;
use mocha_core::blend::device::Device;
use mocha_core::{Error, Result};

use crate::chrome::Chrome;

const WIDTH: u32 = 480;
const QUALITY: u8 = 82;
const PLAIN: [&str; 2] = ["svg", "avif"];

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Screen(String),
    Photo(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Job {
    pub source: Source,
    pub stamp: u64,
}

#[derive(Clone)]
pub struct Covers {
    dir: PathBuf,
    chrome: Chrome,
}

impl Covers {
    pub fn new(dir: PathBuf, chrome: Chrome) -> Self {
        Self { dir, chrome }
    }

    pub fn find(&self, job: &Job) -> Option<PathBuf> {
        if let Source::Photo(path) = &job.source
            && PLAIN.contains(&ext(path).as_str())
        {
            return Some(path.clone());
        }
        let file = self.place(job);
        file.is_file().then_some(file)
    }

    pub fn make(&self, job: &Job) -> Result<PathBuf> {
        let jpeg = match &job.source {
            Source::Screen(url) => self.chrome.cover(url, Device::Desktop, WIDTH)?,
            Source::Photo(path) => shrink(path)?,
        };
        let file = self.place(job);
        fs::create_dir_all(&self.dir)?;
        self.forget(job);
        fs::write(&file, jpeg)?;
        Ok(file)
    }

    fn forget(&self, job: &Job) {
        let prefix = format!("{}-", key(job));
        for entry in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    fn place(&self, job: &Job) -> PathBuf {
        self.dir.join(format!("{}-{}.jpg", key(job), job.stamp))
    }
}

fn key(job: &Job) -> String {
    let mut hasher = DefaultHasher::new();
    job.source.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn ext(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}

fn shrink(path: &Path) -> Result<Vec<u8>> {
    let failed = |error: image::ImageError| Error(format!("{}: {error}", path.display()));
    let data = fs::read(path)?;
    let format = image::guess_format(&data).or_else(|_| ImageFormat::from_path(path));
    let photo = image::load_from_memory_with_format(&data, format.map_err(failed)?);
    let photo = photo.map_err(failed)?;
    let small = if photo.width() > WIDTH {
        photo.thumbnail(WIDTH, WIDTH * 4)
    } else {
        photo
    };
    let mut jpeg = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut jpeg, QUALITY);
    small
        .into_rgb8()
        .write_with_encoder(encoder)
        .map_err(failed)?;
    Ok(jpeg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, process};

    #[test]
    fn a_photo_gets_small_once_per_change() {
        let dir = env::temp_dir().join(format!("mocha-covers-{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        let photo = dir.join("foto.png");
        image::RgbImage::new(1200, 600).save(&photo).unwrap();
        let covers = Covers::new(dir.join("cache"), Chrome::default());
        let job = |stamp| Job {
            source: Source::Photo(photo.clone()),
            stamp,
        };
        assert!(covers.find(&job(1)).is_none());
        let made = covers.make(&job(1)).unwrap();
        assert_eq!(covers.find(&job(1)).as_ref(), Some(&made));
        assert_eq!(image::image_dimensions(&made).unwrap(), (480, 240));
        covers.make(&job(2)).unwrap();
        assert!(!made.exists() && covers.find(&job(2)).is_some());
        fs::remove_dir_all(dir).unwrap();
    }
}
