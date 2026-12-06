//! O lado nativo e pequeno de proposito: primitivas de disco presas a pasta do
//! vault, um watcher que avisa a webview quando algo muda (o MCP escreve direto
//! nos arquivos) e o protocolo `mocha://`, que serve os HTML dos blends para os
//! iframes. A logica do vault mora no `@mocha/core`, que o MCP tambem usa.

use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Cursor,
    path::{Path, PathBuf},
    sync::{mpsc, Condvar, Mutex},
    time::{Duration, Instant, UNIX_EPOCH},
};

use image::{codecs::jpeg::JpegEncoder, metadata::Orientation, DynamicImage, ImageDecoder, ImageFormat, ImageReader};

use notify::{
    event::{AccessKind, AccessMode},
    Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};
use percent_encoding::{percent_decode_str, utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use tauri::{
    http,
    ipc::{InvokeBody, Request, Response},
    path::BaseDirectory,
    AppHandle, Emitter, Manager, State,
};
use ureq::ResponseExt;

type CmdResult<T> = Result<T, String>;

#[derive(Default)]
struct AppState {
    vault: Mutex<Option<PathBuf>>,
    // Guardado so para nao ser derrubado: o watcher para quando sai de escopo.
    watcher: Mutex<Option<RecommendedWatcher>>,
}

#[derive(Serialize, Deserialize, Default)]
struct Config {
    vault: Option<String>,
}

#[derive(Serialize)]
struct Entry {
    name: String,
    dir: bool,
    mtime: f64,
    size: u64,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn config_path(app: &AppHandle) -> CmdResult<PathBuf> {
    Ok(app.path().app_config_dir().map_err(err)?.join("config.json"))
}

fn load_config(app: &AppHandle) -> Config {
    config_path(app)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_config(app: &AppHandle, config: &Config) -> CmdResult<()> {
    let path = config_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(err)?;
    }
    fs::write(path, serde_json::to_string_pretty(config).map_err(err)?).map_err(err)
}

fn root(state: &AppState) -> CmdResult<PathBuf> {
    state
        .vault
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "vault nao configurado".into())
}

/// Caminho relativo ao vault, sem `..` nem raiz: nada aqui sai da pasta.
fn resolve(root: &Path, rel: &str) -> CmdResult<PathBuf> {
    let mut out = root.to_path_buf();
    for seg in rel.split(['/', '\\']) {
        match seg {
            "" | "." => continue,
            ".." => return Err(format!("caminho nao pode subir de pasta: {rel}")),
            s if s.contains(':') => return Err(format!("caminho invalido: {rel}")),
            s => out.push(s),
        }
    }
    Ok(out)
}

fn path_in(state: &AppState, rel: &str) -> CmdResult<PathBuf> {
    resolve(&root(state)?, rel)
}

fn ensure_parent(path: &Path) -> CmdResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(err)?;
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_dir(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        fs::copy(from, to).map(|_| ())
    }
}

/// Muda algo no disco -> evento `vault:changed` com os caminhos relativos,
/// agrupados em janelas de 120ms (salvar um arquivo gera varios eventos).
fn start_watcher(app: &AppHandle, root: &Path) -> CmdResult<RecommendedWatcher> {
    let (tx, rx) = mpsc::channel::<PathBuf>();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
        let Ok(event) = res else { return };
        // O inotify tambem avisa quando um arquivo so e aberto para leitura. Sem
        // este filtro, mostrar o blend (que le o arquivo) contaria como mudanca,
        // recarregaria o iframe, leria de novo, e assim em laco.
        if let EventKind::Access(kind) = event.kind {
            if kind != AccessKind::Close(AccessMode::Write) {
                return;
            }
        }
        for path in event.paths {
            let _ = tx.send(path);
        }
    })
    .map_err(err)?;
    watcher.watch(root, RecursiveMode::Recursive).map_err(err)?;

    let app = app.clone();
    let base = root.to_path_buf();
    // A thread acaba sozinha quando o watcher cai (troca de vault): o `tx` vai
    // junto e o `recv` devolve erro.
    std::thread::spawn(move || {
        while let Ok(first) = rx.recv() {
            let started = Instant::now();
            let mut batch = vec![first];
            while started.elapsed() < Duration::from_secs(1) {
                match rx.recv_timeout(Duration::from_millis(120)) {
                    Ok(path) => batch.push(path),
                    Err(_) => break,
                }
            }
            let mut paths: Vec<String> = batch
                .iter()
                .filter_map(|p| p.strip_prefix(&base).ok())
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .filter(|p| !p.is_empty())
                .collect();
            paths.sort();
            paths.dedup();
            if !paths.is_empty() {
                let _ = app.emit("vault:changed", paths);
            }
        }
    });
    Ok(watcher)
}

fn open_vault(app: &AppHandle, state: &AppState, path: &Path) -> CmdResult<PathBuf> {
    fs::create_dir_all(path.join("ideias")).map_err(err)?;
    // Canonico porque o watcher devolve caminhos canonicos, e o `strip_prefix`
    // falharia se a pasta escolhida passasse por um symlink.
    let canonical = fs::canonicalize(path).map_err(err)?;
    let watcher = start_watcher(app, &canonical)?;
    *state.vault.lock().unwrap() = Some(canonical.clone());
    *state.watcher.lock().unwrap() = Some(watcher);
    Ok(canonical)
}

// ------------------------------------------------------------------ vault

#[tauri::command]
fn vault_get(state: State<'_, AppState>) -> Option<String> {
    state
        .vault
        .lock()
        .unwrap()
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn vault_default(app: AppHandle) -> CmdResult<String> {
    let home = app.path().home_dir().map_err(err)?;
    Ok(home.join("Mocha").to_string_lossy().into_owned())
}

#[tauri::command]
fn vault_set(app: AppHandle, state: State<'_, AppState>, path: String) -> CmdResult<String> {
    let canonical = open_vault(&app, &state, Path::new(&path))?;
    let vault = canonical.to_string_lossy().into_owned();
    save_config(&app, &Config { vault: Some(vault.clone()) })?;
    Ok(vault)
}

/// O servidor MCP vai junto no pacote, como recurso; o agente roda ele com node.
#[tauri::command]
fn mcp_entry(app: AppHandle) -> Option<String> {
    app.path()
        .resolve("mcp/mocha-mcp.js", BaseDirectory::Resource)
        .ok()
        .filter(|p| p.exists())
        .map(|p| p.to_string_lossy().into_owned())
}

// ------------------------------------------------------------------- disco
// `async` para rodar fora da thread principal: comando sincrono no Tauri
// trava a janela enquanto o disco responde.

#[tauri::command]
async fn fs_read_text(state: State<'_, AppState>, path: String) -> CmdResult<String> {
    fs::read_to_string(path_in(&state, &path)?).map_err(err)
}

#[tauri::command]
async fn fs_read_bytes(state: State<'_, AppState>, path: String) -> CmdResult<Response> {
    Ok(Response::new(fs::read(path_in(&state, &path)?).map_err(err)?))
}

#[tauri::command]
async fn fs_write_text(state: State<'_, AppState>, path: String, content: String) -> CmdResult<()> {
    let target = path_in(&state, &path)?;
    ensure_parent(&target)?;
    fs::write(target, content).map_err(err)
}

/// Corpo cru em vez de JSON: imagem colada no briefing passaria como array de
/// numeros, quatro vezes maior. O caminho vem no cabecalho `x-path`.
#[tauri::command]
async fn fs_write_bytes(state: State<'_, AppState>, request: Request<'_>) -> CmdResult<()> {
    let header = request
        .headers()
        .get("x-path")
        .and_then(|v| v.to_str().ok())
        .ok_or("falta o cabecalho x-path")?;
    let rel = percent_decode_str(header).decode_utf8_lossy();
    let InvokeBody::Raw(data) = request.body() else {
        return Err("corpo precisa ser binario".into());
    };
    let target = path_in(&state, &rel)?;
    ensure_parent(&target)?;
    fs::write(target, data).map_err(err)
}

#[tauri::command]
async fn fs_list(state: State<'_, AppState>, path: String) -> CmdResult<Vec<Entry>> {
    let dir = path_in(&state, &path)?;
    let read = match fs::read_dir(&dir) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(err(e)),
    };
    let mut entries = vec![];
    for item in read.flatten() {
        let Ok(meta) = fs::metadata(item.path()) else { continue };
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as f64)
            .unwrap_or(0.0);
        entries.push(Entry {
            name: item.file_name().to_string_lossy().into_owned(),
            dir: meta.is_dir(),
            mtime,
            size: meta.len(),
        });
    }
    Ok(entries)
}

#[tauri::command]
async fn fs_exists(state: State<'_, AppState>, path: String) -> CmdResult<bool> {
    Ok(path_in(&state, &path)?.exists())
}

#[tauri::command]
async fn fs_mkdir(state: State<'_, AppState>, path: String) -> CmdResult<()> {
    fs::create_dir_all(path_in(&state, &path)?).map_err(err)
}

#[tauri::command]
async fn fs_rename(state: State<'_, AppState>, from: String, to: String) -> CmdResult<()> {
    let target = path_in(&state, &to)?;
    ensure_parent(&target)?;
    fs::rename(path_in(&state, &from)?, target).map_err(err)
}

#[tauri::command]
async fn fs_copy(state: State<'_, AppState>, from: String, to: String) -> CmdResult<()> {
    let target = path_in(&state, &to)?;
    if target.exists() {
        return Err(format!("ja existe: {to}"));
    }
    copy_dir(&path_in(&state, &from)?, &target).map_err(err)
}

#[tauri::command]
async fn fs_remove(state: State<'_, AppState>, path: String) -> CmdResult<()> {
    let target = path_in(&state, &path)?;
    if target == root(&state)? {
        return Err("nao da para remover o vault".into());
    }
    match fs::metadata(&target) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(target).map_err(err),
        Ok(_) => fs::remove_file(target).map_err(err),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(err(e)),
    }
}

// ------------------------------------------------------------------- rede
// Um GET cru para o `@mocha/core` baixar referencias da web, que a webview nao
// busca em outra origem (CORS). O que buscar e o que fazer com a resposta
// (og:image, Pinterest) fica no core.

const MAX_DOWNLOAD: u64 = 30 * 1024 * 1024;
const USER_AGENT: &str = "mocha/0.1 (+https://github.com/valb-mig/mocha.app)";

#[tauri::command]
async fn http_get(url: String) -> CmdResult<Response> {
    tauri::async_runtime::spawn_blocking(move || fetch(&url))
        .await
        .map_err(err)?
}

fn fetch(url: &str) -> CmdResult<Response> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err(format!("so links http e https: {url}"));
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent(USER_AGENT)
        .build()
        .into();
    let mut res = agent
        .get(url)
        .header("Accept", "text/html,image/*;q=0.9,*/*;q=0.8")
        .call()
        .map_err(err)?;
    let final_url = res.get_uri().to_string();
    let kind = res
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let body = res
        .body_mut()
        .with_config()
        .limit(MAX_DOWNLOAD)
        .read_to_vec()
        .map_err(err)?;
    Ok(Response::new(frame(&final_url, &kind, body)))
}

/// `[u32 LE: tamanho do cabecalho][cabecalho JSON {url, type}][corpo]`: o corpo
/// vai em bytes, sem base64.
fn frame(url: &str, kind: &str, body: Vec<u8>) -> Vec<u8> {
    let head = serde_json::json!({ "url": url, "type": kind }).to_string();
    let mut out = Vec::with_capacity(4 + head.len() + body.len());
    out.extend((head.len() as u32).to_le_bytes());
    out.extend(head.as_bytes());
    out.extend(body);
    out
}

// ----------------------------------------------------------- mocha://
//
// `mocha://localhost/<caminho>` serve o vault inteiro para o app (imagens do
// briefing, assets). `mocha://v<n>.<slug em hex>/<arquivo>` serve uma versao de
// blend so: cada versao e uma origem propria. O iframe precisa de
// `allow-same-origin` para o WebKitGTK carregar o tokens.css e os assets da
// tela (com origem opaca ele recusa), e com a origem presa a versao o HTML de
// um agente ainda nao le o resto do vault nem alcanca o app.

fn decode_hex(hex: &str) -> Option<String> {
    if hex.len() % 2 != 0 {
        return None;
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    String::from_utf8(bytes).ok()
}

fn serve_root(vault: &Path, host: &str) -> CmdResult<PathBuf> {
    // No Windows o WebView2 entrega tudo como http://mocha.localhost.
    if host.is_empty() || host == "localhost" || host == "mocha.localhost" {
        return Ok(vault.to_path_buf());
    }
    let mut labels = host.split('.');
    let version = labels
        .next()
        .and_then(|v| v.strip_prefix('v'))
        .and_then(|n| n.parse::<u32>().ok())
        .ok_or("host invalido")?;
    let slug = decode_hex(&labels.collect::<String>()).ok_or("host invalido")?;
    resolve(vault, &format!("ideias/{slug}/blends/v{version}"))
}

const FROZEN: &str = "<style>*,*::before,*::after{animation:none!important;transition:none!important}</style><script>requestAnimationFrame=()=>0;setInterval=()=>0;addEventListener('load',()=>{document.getAnimations().forEach(a=>a.pause());document.querySelectorAll('svg').forEach(s=>s.pauseAnimations())})</script>";

fn tag_end(lower: &[u8], tag: &[u8]) -> Option<usize> {
    (0..lower.len())
        .find(|&i| {
            lower[i..].starts_with(tag)
                && matches!(lower.get(i + tag.len()), Some(b'>' | b' ' | b'\t' | b'\n' | b'\r'))
        })
        .and_then(|i| lower[i..].iter().position(|&b| b == b'>').map(|j| i + j + 1))
}

const PAUSABLE: &str = "<script>(()=>{let paused=false,held=[],queue=[];const raf=requestAnimationFrame.bind(window),every=setInterval.bind(window);window.requestAnimationFrame=f=>paused?(queue.push(f),0):raf(f);window.setInterval=(f,t,...a)=>every(()=>{if(!paused&&typeof f=='function')f(...a)},t);const set=p=>{if(p===paused)return;paused=p;const svgs=document.querySelectorAll('svg');if(p){held=document.getAnimations().filter(a=>a.playState==='running'&&a.effect&&a.effect.getTiming().iterations===Infinity);held.forEach(a=>a.pause());svgs.forEach(s=>s.pauseAnimations())}else{held.forEach(a=>a.play());held=[];svgs.forEach(s=>s.unpauseAnimations());queue.splice(0).forEach(f=>raf(f))}};addEventListener('message',e=>{if(e.source===parent&&e.data&&typeof e.data.mocha==='string')set(e.data.mocha==='pause')})})()</script>";

/// Revisao: as telas do visor falam com o app sobre rolagem e areas marcadas
/// (`revisao.js`, o mesmo que o `pnpm dev:web` injeta).
const REVISAO: &str = concat!("<script>", include_str!("revisao.js"), "</script>");

fn inject(html: &[u8], snippet: &str) -> Vec<u8> {
    let lower = html.to_ascii_lowercase();
    let at = tag_end(&lower, b"<head")
        .or_else(|| tag_end(&lower, b"<html"))
        .or_else(|| tag_end(&lower, b"<!doctype"))
        .unwrap_or(0);
    [&html[..at], snippet.as_bytes(), &html[at..]].concat()
}

// ------------------------------------------------------------- miniaturas
//
// `?thumb` numa imagem devolve ela com no maximo THUMB_WIDTH de largura. O
// WebKitGTK guarda cada imagem visivel decodificada no tamanho original (uma
// foto de 12 MP ocupa ~48 MB), e o quadro de referencias com fotos de celular
// passava de 600 MB so para mostrar uma tela. A miniatura fica no cache do app,
// fora do vault, com o nome tirado do caminho, da data e do tamanho do arquivo:
// trocou a imagem, muda a miniatura.

const THUMB_WIDTH: u32 = 640;
const THUMB_EXTS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "gif"];

/// Gerar decodifica a imagem inteira, dezenas de MB numa foto: duas por vez.
static THUMB_SLOTS: (Mutex<usize>, Condvar) = (Mutex::new(2), Condvar::new());

struct ThumbSlot;

impl ThumbSlot {
    fn take() -> ThumbSlot {
        let (lock, free) = &THUMB_SLOTS;
        let mut left = free.wait_while(lock.lock().unwrap(), |n| *n == 0).unwrap();
        *left -= 1;
        ThumbSlot
    }
}

impl Drop for ThumbSlot {
    fn drop(&mut self) {
        let (lock, free) = &THUMB_SLOTS;
        *lock.lock().unwrap() += 1;
        free.notify_one();
    }
}

/// `None`: a imagem ja cabe, vai a original.
fn thumbnail(cache: &Path, path: &Path) -> CmdResult<Option<(&'static str, Vec<u8>)>> {
    let meta = fs::metadata(path).map_err(err)?;
    let mtime = meta.modified().map_err(err)?.duration_since(UNIX_EPOCH).map_err(err)?;
    let key = hash_hex(&(path, mtime.as_nanos(), meta.len(), THUMB_WIDTH));
    for (ext, mime) in [("jpg", "image/jpeg"), ("png", "image/png")] {
        if let Ok(bytes) = fs::read(cache.join(format!("{key}.{ext}"))) {
            return Ok(Some((mime, bytes)));
        }
    }

    let mut decoder = ImageReader::open(path)
        .map_err(err)?
        .with_guessed_format()
        .map_err(err)?
        .into_decoder()
        .map_err(err)?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let (w, h) = decoder.dimensions();
    let turned = matches!(
        orientation,
        Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipH | Orientation::Rotate270FlipH
    );
    if (if turned { h } else { w }) <= THUMB_WIDTH {
        return Ok(None);
    }

    let _slot = ThumbSlot::take();
    let mut image = DynamicImage::from_decoder(decoder).map_err(err)?;
    image.apply_orientation(orientation);
    let small = image.thumbnail(THUMB_WIDTH, u32::MAX);
    drop(image);
    let mut bytes = Vec::new();
    // Com transparencia (um logo em PNG) fica PNG; foto vira JPEG.
    let (ext, mime) = if small.color().has_alpha() {
        small.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png).map_err(err)?;
        ("png", "image/png")
    } else {
        JpegEncoder::new_with_quality(&mut bytes, 82)
            .encode_image(&small.to_rgb8())
            .map_err(err)?;
        ("jpg", "image/jpeg")
    };

    // Sem cache (disco cheio, sem permissao) a miniatura sai do mesmo jeito.
    let target = cache.join(format!("{key}.{ext}"));
    let partial = cache.join(format!("{key}.{ext}.parcial"));
    let _ = fs::create_dir_all(cache)
        .and_then(|_| fs::write(&partial, &bytes))
        .and_then(|_| fs::rename(&partial, &target));
    Ok(Some((mime, bytes)))
}

fn hash_hex(value: &impl Hash) -> String {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

// ------------------------------------------------------------------ capas
//
// `?capa` numa tela de blend devolve um print dela, JPEG de 640x400. A lista
// de ideias mostrava cada capa num iframe rodando o HTML (congelado, mas ainda
// uma pagina inteira por cartao); agora mostra a imagem. O print sai de uma
// janela escondida do proprio WebKit, na origem da versao e com `?thumb`, e
// fica no cache do app: uma por tela, trocada quando a versao muda (`?v=`).

const COVER_VIEWPORT: (f64, f64) = (1440.0, 900.0);
const COVER_WIDTH: i32 = 640;

/// Uma captura por vez: cada uma abre uma janela e um processo do WebKit.
static CAPTURES: Mutex<u32> = Mutex::new(0);

fn cover(app: &AppHandle, cache: &Path, rel: &str, stamp: &str) -> CmdResult<Vec<u8>> {
    let screen = hash_hex(&rel);
    let target = cache.join(format!("{screen}-{}.jpg", hash_hex(&stamp)));
    if let Ok(bytes) = fs::read(&target) {
        return Ok(bytes);
    }
    let url = blend_url(rel).ok_or("so tela de blend tem capa")?;
    let mut count = CAPTURES.lock().unwrap();
    // Quem esperou na fila pode achar a capa pronta.
    if let Ok(bytes) = fs::read(&target) {
        return Ok(bytes);
    }
    *count += 1;
    let shot = capture(app, &format!("capa-{count}"), &url)?;
    drop(count);

    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, 60)
        .encode_image(&shot)
        .map_err(err)?;
    let previous = format!("{screen}-");
    for entry in fs::read_dir(cache).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(&previous) {
            let _ = fs::remove_file(entry.path());
        }
    }
    let partial = target.with_extension("jpg.parcial");
    let _ = fs::create_dir_all(cache)
        .and_then(|_| fs::write(&partial, &bytes))
        .and_then(|_| fs::rename(&partial, &target));
    Ok(bytes)
}

/// `ideias/<slug>/blends/v<n>/<arquivo>` -> a tela na origem da versao (como o
/// `frameUrl` do app), congelada.
fn blend_url(rel: &str) -> Option<String> {
    let mut parts = rel.trim_start_matches('/').splitn(5, '/');
    let (root, slug, blends, version, file) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    if root != "ideias" || blends != "blends" || version.strip_prefix('v')?.parse::<u32>().is_err() {
        return None;
    }
    let hex: String = slug.bytes().map(|b| format!("{b:02x}")).collect();
    let host: Vec<_> = hex.as_bytes().chunks(60).map(String::from_utf8_lossy).collect();
    let file: Vec<_> = file
        .split('/')
        .map(|segment| utf8_percent_encode(segment, NON_ALPHANUMERIC).to_string())
        .collect();
    Some(format!("mocha://{version}.{}/{}?thumb", host.join("."), file.join("/")))
}

#[cfg(target_os = "linux")]
fn capture(app: &AppHandle, label: &str, url: &str) -> CmdResult<image::RgbImage> {
    use gtk::prelude::*;
    use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt};

    let (loaded, on_loaded) = mpsc::channel();
    let window = tauri::WebviewWindowBuilder::new(app, label, tauri::WebviewUrl::External(url.parse().map_err(err)?))
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .inner_size(COVER_VIEWPORT.0, COVER_VIEWPORT.1)
        .on_page_load(move |_, page| {
            if page.event() == tauri::webview::PageLoadEvent::Finished {
                let _ = loaded.send(());
            }
        })
        .build()
        .map_err(err)?;

    let (shot, on_shot) = mpsc::channel();
    let result = window
        .with_webview(|webview| {
            // O WebKit so desenha em janela realizada; realizar sem mostrar
            // nao poe nada na tela.
            let mut widget = webview.inner().upcast::<gtk::Widget>();
            while let Some(parent) = widget.parent() {
                widget.show();
                widget = parent;
            }
            widget.realize();
        })
        .map_err(err)
        .and_then(|_| on_loaded.recv_timeout(Duration::from_secs(10)).map_err(|_| "a tela nao carregou em 10 s".to_string()))
        .and_then(|_| {
            // Fonte da web costuma chegar depois do load.
            std::thread::sleep(Duration::from_millis(600));
            window
                .with_webview(move |webview| {
                    let none = None::<&webkit2gtk::gio::Cancellable>;
                    webview.inner().snapshot(SnapshotRegion::Visible, SnapshotOptions::NONE, none, move |surface| {
                        let _ = shot.send(surface.map_err(err).and_then(|s| shrink(&s)));
                    });
                })
                .map_err(err)
        })
        .and_then(|_| {
            on_shot
                .recv_timeout(Duration::from_secs(10))
                .map_err(|_| "o print nao saiu em 10 s".to_string())
                .and_then(|shot| shot)
        });
    // Fechar a janela nao encerra o processo do WebKit dela (ficava ~100 MB
    // por captura ate o app fechar): encerra antes.
    let _ = window.with_webview(|webview| webview.inner().terminate_web_process());
    let _ = window.destroy();
    result
}

/// O print (1440 de largura, ou o dobro em tela HiDPI) reduzido para COVER_WIDTH.
#[cfg(target_os = "linux")]
fn shrink(shot: &gtk::cairo::Surface) -> CmdResult<image::RgbImage> {
    use gtk::cairo::{Context, Filter, Format, ImageSurface};

    let source = ImageSurface::try_from(shot.clone()).map_err(|_| "print sem imagem".to_string())?;
    let scale = f64::from(COVER_WIDTH) / f64::from(source.width());
    let height = (f64::from(source.height()) * scale).round() as i32;
    let mut target = ImageSurface::create(Format::Rgb24, COVER_WIDTH, height).map_err(err)?;
    {
        let cr = Context::new(&target).map_err(err)?;
        cr.scale(scale, scale);
        cr.set_source_surface(shot, 0.0, 0.0).map_err(err)?;
        cr.source().set_filter(Filter::Good);
        cr.paint().map_err(err)?;
    }
    target.flush();
    let stride = target.stride() as usize;
    let data = target.data().map_err(err)?;
    // Rgb24 no cairo: B, G, R e um byte vazio por pixel.
    Ok(image::RgbImage::from_fn(COVER_WIDTH as u32, height as u32, |x, y| {
        let i = y as usize * stride + x as usize * 4;
        image::Rgb([data[i + 2], data[i + 1], data[i]])
    }))
}

#[cfg(not(target_os = "linux"))]
fn capture(_: &AppHandle, _: &str, _: &str) -> CmdResult<image::RgbImage> {
    Err("print das telas so no Linux, por enquanto".into())
}

/// Resposta que nunca muda para a mesma URL (que leva a data do arquivo em `?v=`).
fn immutable(mime: &str, body: Vec<u8>) -> http::Response<Vec<u8>> {
    http::Response::builder()
        .status(200)
        .header("Content-Type", mime)
        .header("Cache-Control", "max-age=31536000, immutable")
        .body(body)
        .unwrap()
}

fn serve(app: &AppHandle, request: &http::Request<Vec<u8>>) -> http::Response<Vec<u8>> {
    let respond = |status: u16, mime: &str, body: Vec<u8>| {
        http::Response::builder()
            .status(status)
            .header("Content-Type", mime)
            .header("Cache-Control", "no-store")
            .body(body)
            .unwrap()
    };
    let state = app.state::<AppState>();
    let rel = percent_decode_str(request.uri().path()).decode_utf8_lossy().into_owned();
    let host = request.uri().host().unwrap_or_default();
    let query = request.uri().query().unwrap_or_default();
    let thumb = query.split('&').any(|p| p == "thumb");
    let capa = query.split('&').any(|p| p == "capa");
    let Ok(mut path) = root(&state)
        .and_then(|vault| serve_root(&vault, host))
        .and_then(|base| resolve(&base, &rel))
    else {
        return respond(400, "text/plain", b"caminho invalido".to_vec());
    };
    if path.is_dir() {
        path.push("index.html");
    }
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    let cache = app.path().app_cache_dir().map_err(err);
    if capa && ext == "html" {
        let stamp = query.split('&').find_map(|p| p.strip_prefix("v=")).unwrap_or_default();
        return match cache.and_then(|dir| cover(app, &dir.join("capas"), &rel, stamp)) {
            Ok(body) => immutable("image/jpeg", body),
            Err(e) => {
                eprintln!("mocha: sem capa de {rel}: {e}");
                respond(404, "text/plain", e.into_bytes())
            }
        };
    }
    if thumb && THUMB_EXTS.contains(&ext.as_str()) {
        match cache.and_then(|dir| thumbnail(&dir.join("miniaturas"), &path)) {
            Ok(Some((mime, body))) => return immutable(mime, body),
            Ok(None) => {}
            Err(e) => eprintln!("mocha: sem miniatura de {}: {e}", path.display()),
        }
    }
    match fs::read(&path) {
        Ok(body) => {
            let guess = mime_guess::from_path(&path).first_or_octet_stream();
            let mime = if guess.type_() == "text" || guess.subtype() == "javascript" || guess.subtype() == "json" {
                format!("{guess}; charset=utf-8")
            } else {
                guess.to_string()
            };
            let body = match (guess.subtype() == "html", thumb) {
                (true, true) => inject(&body, FROZEN),
                (true, false) => inject(&body, &[PAUSABLE, REVISAO].concat()),
                _ => body,
            };
            respond(200, &mime, body)
        }
        Err(_) => respond(404, "text/plain", b"nao encontrado".to_vec()),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .register_asynchronous_uri_scheme_protocol("mocha", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            std::thread::spawn(move || responder.respond(serve(&app, &request)));
        })
        .setup(|app| {
            let handle = app.handle().clone();
            if let Some(vault) = load_config(&handle).vault {
                let state = handle.state::<AppState>();
                if let Err(e) = open_vault(&handle, &state, Path::new(&vault)) {
                    eprintln!("mocha: nao abriu o vault {vault}: {e}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            vault_get,
            vault_default,
            vault_set,
            mcp_entry,
            fs_read_text,
            fs_read_bytes,
            fs_write_text,
            fs_write_bytes,
            fs_list,
            fs_exists,
            fs_mkdir,
            fs_rename,
            fs_copy,
            fs_remove,
            http_get,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o mocha");
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use super::{blend_url, frame, inject, resolve, serve_root, thumbnail, FROZEN, REVISAO, THUMB_WIDTH};

    #[test]
    fn resolve_fica_dentro_do_vault() {
        let root = Path::new("/vault");
        assert_eq!(resolve(root, "").unwrap(), root);
        assert_eq!(resolve(root, "ideias/a/briefing/x.md").unwrap(), root.join("ideias/a/briefing/x.md"));
        assert_eq!(resolve(root, "./ideias//a").unwrap(), root.join("ideias/a"));
        assert!(resolve(root, "../etc/passwd").is_err());
        assert!(resolve(root, "ideias/../../x").is_err());
        assert!(resolve(root, "ideias\\..\\..\\x").is_err());
        assert!(resolve(root, "C:/Windows").is_err());
        // Barra inicial e ignorada: o caminho continua relativo ao vault.
        assert_eq!(resolve(root, "/ideias").unwrap(), root.join("ideias"));
    }

    #[test]
    fn host_de_blend_vira_a_pasta_da_versao() {
        let root = Path::new("/vault");
        assert_eq!(serve_root(root, "localhost").unwrap(), root);
        assert_eq!(serve_root(root, "mocha.localhost").unwrap(), root);
        // "cafe" em hex
        assert_eq!(serve_root(root, "v2.63616665").unwrap(), root.join("ideias/cafe/blends/v2"));
        // slug longo quebrado em varios rotulos
        assert_eq!(serve_root(root, "v1.6361.6665").unwrap(), root.join("ideias/cafe/blends/v1"));
        // ".." em hex
        assert!(serve_root(root, "v1.2e2e").is_err());
        assert!(serve_root(root, "x1.6361").is_err());
        assert!(serve_root(root, "v1.zz").is_err());
    }

    #[test]
    fn trecho_entra_logo_no_head() {
        let frozen = |html: &str| String::from_utf8(inject(html.as_bytes(), FROZEN)).unwrap();
        assert_eq!(
            frozen("<!doctype html><html><head><title>x</title>"),
            format!("<!doctype html><html><head>{FROZEN}<title>x</title>")
        );
        assert_eq!(frozen("<HTML><HEAD lang=\"pt\"><body>"), format!("<HTML><HEAD lang=\"pt\">{FROZEN}<body>"));
        assert_eq!(frozen("<!doctype html><body><header>x"), format!("<!doctype html>{FROZEN}<body><header>x"));
        assert_eq!(frozen("<div>x</div>"), format!("{FROZEN}<div>x</div>"));
    }

    #[test]
    fn resposta_http_leva_cabecalho_antes_do_corpo() {
        let out = frame("https://a.com/x.png", "image/png", vec![1, 2, 3]);
        let size = u32::from_le_bytes(out[..4].try_into().unwrap()) as usize;
        let head: serde_json::Value = serde_json::from_slice(&out[4..4 + size]).unwrap();
        assert_eq!(head["url"], "https://a.com/x.png");
        assert_eq!(head["type"], "image/png");
        assert_eq!(&out[4 + size..], &[1, 2, 3]);
    }

    #[test]
    fn miniatura_reduz_foto_e_guarda_no_cache() {
        let dir = std::env::temp_dir().join(format!("mocha-thumb-{}", std::process::id()));
        let cache = dir.join("cache");
        fs::create_dir_all(&dir).unwrap();
        let foto = dir.join("foto.png");
        image::RgbImage::from_pixel(2000, 1000, image::Rgb([200, 120, 60])).save(&foto).unwrap();
        let pequena = dir.join("pequena.png");
        image::RgbImage::from_pixel(300, 200, image::Rgb([0, 0, 0])).save(&pequena).unwrap();

        let (mime, bytes) = thumbnail(&cache, &foto).unwrap().unwrap();
        assert_eq!(mime, "image/jpeg");
        let small = image::load_from_memory(&bytes).unwrap();
        assert_eq!((small.width(), small.height()), (THUMB_WIDTH, THUMB_WIDTH / 2));
        assert_eq!(fs::read_dir(&cache).unwrap().count(), 1);
        // Segunda vez sai do cache, igual.
        assert_eq!(thumbnail(&cache, &foto).unwrap().unwrap().1, bytes);
        // Imagem que ja cabe vai original.
        assert!(thumbnail(&cache, &pequena).unwrap().is_none());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn capa_abre_a_tela_na_origem_da_versao() {
        let url = blend_url("/ideias/café-corvo/blends/v12/telas/menu fixo.html").unwrap();
        assert_eq!(url, "mocha://v12.636166c3a92d636f72766f/telas/menu%20fixo%2Ehtml?thumb");
        let host = url.trim_start_matches("mocha://").split('/').next().unwrap();
        let root = Path::new("/vault");
        assert_eq!(serve_root(root, host).unwrap(), root.join("ideias/café-corvo/blends/v12"));
        assert!(blend_url("ideias/x/briefing/a.html").is_none());
    }

    #[test]
    fn revisao_vai_inteira_num_script() {
        assert!(REVISAO.starts_with("<script>") && REVISAO.ends_with("</script>"));
        // Um </script> no meio fecharia a tag antes da hora.
        assert_eq!(REVISAO.matches("</script>").count(), 1);
        assert!(REVISAO.contains("revisao: 'area'"));
    }
}
