use std::path::PathBuf;
use std::time::Duration;
use std::{env, fs, process};

use mocha_core::blend::comment::Area;
use mocha_core::blend::device::Device;
use mocha_infra::chrome::{Beat, Chrome, Frames, Press};
use url::Url;

const PAGE: &str = "<!doctype html><meta charset=utf-8><title>x</title>
<style>body { margin: 0 } .larga { width: 600px; height: 1000px }</style>
<div class=larga>oi</div>";

const BUTTON: &str = "<!doctype html><meta charset=utf-8><title>x</title>
<body style='margin:0;background:#fff' onmousedown=\"this.style.background='#000'\"><input autofocus>";

fn frame(frames: &Frames) -> Option<Vec<u8>> {
    loop {
        match frames.next() {
            Ok(Beat::Frame(jpeg)) => return Some(jpeg),
            Ok(Beat::Scroll(..)) => {}
            Err(_) => return None,
        }
    }
}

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
    let (live, frames) = chrome.live(url.as_str(), (390, 844)).unwrap();

    let before = frame(&frames).unwrap();
    assert!(before.starts_with(&[0xff, 0xd8]));
    live.click(Press::Down, 200.0, 400.0).unwrap();
    live.click(Press::Up, 200.0, 400.0).unwrap();
    assert_ne!(frame(&frames).unwrap(), before);

    chrome.close();
    assert!((0..100).any(|_| frame(&frames).is_none()));
    fs::remove_file(file).unwrap();
}

#[test]
fn an_area_knows_what_is_under_it_and_follows_the_scroll() {
    let html = "<!doctype html><meta charset=utf-8><style>body { margin: 0; height: 3000px }
.topo { position: fixed; top: 0; height: 40px; width: 100% } .cartao { margin: 200px 20px; height: 100px }</style>
<div class=topo><b>Marca</b></div><div class='cartao grande' id=um><button class=botao>Salvar</button></div>";
    let (file, url) = page("review", html);
    let chrome = Chrome::default();
    let (live, frames) = chrome.live(url.as_str(), (390, 844)).unwrap();

    let mark = live.measure(22.0, 202.0, 340.0, 90.0).unwrap();
    assert_eq!(mark.target.selector, "div#um.cartao.grande");
    assert_eq!(mark.target.elements[0].classes, ["botao"]);
    assert_eq!((mark.area.y.as_f64(), mark.area.fixed), (Some(202.0), None));
    assert_eq!(
        live.measure(0.0, 0.0, 200.0, 30.0).unwrap().area.fixed,
        Some(true)
    );

    live.scroll(200.0, 400.0, 0.0, 150.0).unwrap();
    let scrolled = (0..200).find_map(|_| match frames.next().unwrap() {
        Beat::Scroll(_, y) if y >= 150.0 => Some(y),
        _ => None,
    });
    assert_eq!(scrolled, Some(150.0));
    let moved = live.measure(22.0, 52.0, 340.0, 90.0).unwrap();
    assert_eq!(moved.area.y.as_f64(), Some(202.0));
    chrome.close();
    fs::remove_file(file).unwrap();
}

#[test]
fn a_paused_page_wakes_up_and_takes_its_new_size() {
    let html = "<!doctype html><meta charset=utf-8><style>@keyframes a { to { opacity: 0 } } b { animation: a 1s infinite }</style>
<body style='margin:0;height:3000px;background:linear-gradient(#fff,#000)'><b>oi</b>
<script>let n = 0; const t = () => { n++; requestAnimationFrame(t) }; t(); console.error(n)</script>";
    let (file, url) = page("wake", html);
    let chrome = Chrome::default();
    let (live, frames) = chrome.live(url.as_str(), (400, 300)).unwrap();
    frame(&frames).unwrap();
    live.finish().unwrap();
    let still = live.pause().unwrap();
    assert_eq!(image::load_from_memory(&still).unwrap().width(), 400);
    live.resize((300, 500)).unwrap();
    live.resume().unwrap();
    let sizes = (0..20).map(|_| image::load_from_memory(&frame(&frames).unwrap()).unwrap());
    let fitted = sizes
        .into_iter()
        .find(|seen| (seen.width(), seen.height()) == (300, 500));
    assert!(fitted.is_some());
    live.scroll(100.0, 100.0, 0.0, 200.0).unwrap();
    let scrolled =
        (0..200).any(|_| matches!(frames.next().unwrap(), Beat::Scroll(_, y) if y == 200.0));
    assert!(scrolled);
    chrome.close();
    fs::remove_file(file).unwrap();
}

#[test]
fn waking_twice_still_shows_what_changed() {
    let html = "<!doctype html><meta charset=utf-8><body style='margin:0;height:3000px;background:linear-gradient(#fff,#000)'>";
    let (file, url) = page("twice", html);
    let chrome = Chrome::default();
    let (live, frames) = chrome.live(url.as_str(), (400, 300)).unwrap();
    let first = frame(&frames).unwrap();
    let (tell, seen) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        while let Some(jpeg) = frame(&frames) {
            let _ = tell.send(jpeg);
        }
    });
    let area = |y: u32| Area {
        x: 0.into(),
        y: y.into(),
        width: 9.into(),
        height: 9.into(),
        fixed: None,
    };
    for turn in 1..=6 {
        std::thread::sleep(Duration::from_millis(150));
        while seen.try_recv().is_ok() {}
        live.resume().unwrap();
        live.reveal(&area(turn % 2 * 2000 + 400)).unwrap();
        let mut last = first.clone();
        while let Ok(jpeg) = seen.recv_timeout(Duration::from_millis(500)) {
            last = jpeg;
        }
        let shade = image::load_from_memory(&last)
            .unwrap()
            .into_luma8()
            .get_pixel(200, 150)
            .0[0];
        assert_eq!(shade < 128, turn % 2 == 1, "volta {turn}: tom {shade}");
    }
    drop(live);
    chrome.close();
    fs::remove_file(file).unwrap();
}
