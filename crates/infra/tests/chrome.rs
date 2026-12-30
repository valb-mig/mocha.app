use std::{env, fs, process};

use mocha_core::blend::device::Device;
use mocha_infra::chrome::Chrome;
use url::Url;

const PAGE: &str = "<!doctype html><meta charset=utf-8><title>x</title>
<style>body { margin: 0 } .larga { width: 600px; height: 1000px }</style>
<div class=larga>oi</div>";

#[test]
fn a_page_is_seen_and_measured() {
    let file = env::temp_dir().join(format!("mocha-page-{}.html", process::id()));
    fs::write(&file, PAGE).unwrap();
    let url = Url::from_file_path(&file).unwrap();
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
