use std::path::PathBuf;
use std::{env, fs, process};

use mocha_core::blend::device::Device;
use mocha_infra::chrome::{Chrome, Press};
use url::Url;

const PAGE: &str = "<!doctype html><meta charset=utf-8><title>x</title>
<style>body { margin: 0 } .larga { width: 600px; height: 1000px }</style>
<div class=larga>oi</div>";

const BUTTON: &str = "<!doctype html><meta charset=utf-8><title>x</title>
<body style='margin:0;background:#fff' onmousedown=\"this.style.background='#000'\"><input autofocus>";

fn page(name: &str, html: &str) -> (PathBuf, Url) {
    let file = env::temp_dir().join(format!("mocha-{name}-{}.html", process::id()));
    fs::write(&file, html).unwrap();
    let url = Url::from_file_path(&file).unwrap();
    (file, url)
}

#[test]
fn a_page_is_seen_and_measured() {
    let (file, url) = page("still", PAGE);
    let chrome = Chrome::default();

    let shot = chrome.shot(url.as_str(), Device::Mobile, true).unwrap();
    assert_eq!((shot.width, shot.height, shot.cut), (390, 1000, false));
    assert!(shot.png.starts_with("iVBOR"));

    let wide = chrome.inspect(url.as_str(), Device::Mobile).unwrap();
    assert_eq!(wide["problemas"][0]["tipo"], "rolagem lateral");
    let fits = chrome.inspect(url.as_str(), Device::Desktop).unwrap();
    assert_eq!(fits["total"], 0);

    chrome.close();
    fs::remove_file(file).unwrap();
}

#[test]
fn a_live_page_answers_to_the_pointer() {
    let (file, url) = page("live", BUTTON);
    let chrome = Chrome::default();
    let (live, frames) = chrome.live(url.as_str(), Device::Mobile).unwrap();

    let before = frames.next().unwrap();
    assert!(before.starts_with(&[0xff, 0xd8]));
    live.click(Press::Down, 200.0, 400.0).unwrap();
    live.click(Press::Up, 200.0, 400.0).unwrap();
    assert_ne!(frames.next().unwrap(), before);

    chrome.close();
    assert!((0..100).any(|_| frames.next().is_err()));
    fs::remove_file(file).unwrap();
}
