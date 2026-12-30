use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::input::InputState;
use gpui_kit::component::window_corner_radii;
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::blend::Screen;
use mocha_core::blend::device::Device;
use mocha_core::blend::usage::Usage;
use mocha_core::idea::Kind;
use mocha_core::path;
use mocha_infra::cover::Covers;
use mocha_infra::frame::Frames;
use mocha_infra::os;
use mocha_infra::watch::Watch;

use super::board::Naming;
use super::covers::Gallery;
use super::data::{self, Home, Open};
use super::editor::Editor;
use super::glyph::Glyph;
use super::palette::{self, Chosen, Do, Palette, Pick};
use super::place::{Names, Place, Step};
use super::rows::Row;
use super::stage::Stage;
use super::viewer::Viewer;
use super::{frame, header, theme};
use crate::desk::Desk;

const CONTEXT: &str = "Room";
const REST: Duration = Duration::from_millis(500);
const OVERDRAW: Pixels = px(400.);
pub const NARROW: Pixels = px(1080.);

actions!(room, [Search, Up, ToggleSidebar, Browser, Review, Paste]);

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-k", Search, None),
        KeyBinding::new("escape", Up, Some(CONTEXT)),
        KeyBinding::new("alt-left", Up, Some(CONTEXT)),
        KeyBinding::new("ctrl-b", ToggleSidebar, Some(CONTEXT)),
        KeyBinding::new("ctrl-v", Paste, Some("Room && !Input && !Viewer")),
        KeyBinding::new("ctrl-r", Review, Some(CONTEXT)),
        KeyBinding::new("ctrl-o", Browser, Some(CONTEXT)),
    ]);
}

pub struct Room {
    pub desk: Desk,
    pub place: Place,
    pub version: Option<u32>,
    pub home: Option<Arc<Home>>,
    pub open: Option<Arc<Open>>,
    pub usage: Option<(String, Usage)>,
    pub device: Device,
    pub gallery: Entity<Gallery>,
    pub stage: Option<Entity<Stage>>,
    pub folded: HashSet<String>,
    pub sidebar: bool,
    pub reviewing: bool,
    pub chosen: Option<String>,
    pub notice: Option<String>,
    pub list: ListState,
    pub page: ScrollHandle,
    pub rows: Rc<Vec<Row>>,
    laid: Option<usize>,
    palette: Option<(Entity<Palette>, Subscription)>,
    pub editor: Option<(Entity<Editor>, Subscription)>,
    pub viewer: Option<(Entity<Viewer>, Subscription)>,
    pub folder: Option<String>,
    pub naming: Option<(Naming, Entity<InputState>, Subscription)>,
    focus: FocusHandle,
    frames: Frames,
    moving: Option<Task<()>>,
    reading: Option<Task<()>>,
    opening: Option<Task<()>>,
    _watching: Task<()>,
}

impl Room {
    pub fn new(
        desk: Desk,
        frames: Frames,
        first: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let covers = Covers::new(os::cache().join("mocha/capas"), desk.chrome.clone());
        let gallery = cx.new(|_| Gallery::new(covers));
        cx.observe(&gallery, |_, _, cx| cx.notify()).detach();
        cx.observe_window_bounds(window, Self::moved).detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let watching = watch(&desk, window, cx);
        let mut room = Self {
            desk,
            place: Place::Home,
            version: None,
            home: None,
            open: None,
            usage: None,
            device: Device::Desktop,
            gallery,
            stage: None,
            folded: HashSet::new(),
            sidebar: true,
            reviewing: false,
            chosen: None,
            notice: None,
            list: ListState::new(0, ListAlignment::Top, OVERDRAW),
            page: ScrollHandle::new(),
            rows: Rc::default(),
            laid: None,
            palette: None,
            editor: None,
            viewer: None,
            folder: None,
            naming: None,
            focus,
            frames,
            moving: None,
            reading: None,
            opening: None,
            _watching: watching,
        };
        room.read(cx);
        room.go(first, cx);
        room
    }

    fn moved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.moving = Some(cx.spawn_in(window, async move |room, cx| {
            cx.background_executor().timer(REST).await;
            room.update_in(cx, |room, window, cx| {
                room.frames.save(&frame::now(window, cx)).ok();
            })
            .ok();
        }));
    }

    pub fn go(&mut self, place: Place, cx: &mut Context<Self>) {
        let same = place.slug() == self.place.slug();
        if place != self.place {
            self.gallery.update(cx, |gallery, _| gallery.leave());
            self.laid = None;
            self.editor = None;
            self.viewer = None;
            self.naming = None;
            self.folder = None;
        }
        self.place = place;
        if !same {
            self.open = None;
            self.version = None;
            self.folded.clear();
            self.enter(cx);
        }
        self.show(cx);
        cx.notify();
    }

    pub fn pick(&mut self, version: u32, cx: &mut Context<Self>) {
        self.version = Some(version);
        self.enter(cx);
    }

    pub fn turn(&mut self, device: Device, cx: &mut Context<Self>) {
        self.device = device;
        self.show(cx);
        cx.notify();
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let desk = self.desk.clone();
        let read = cx.background_spawn(async move { Home::read(&desk) });
        self.reading = Some(cx.spawn(async move |room, cx| {
            let home = read.await;
            room.update(cx, |room, cx| {
                match home {
                    Ok(home) => {
                        room.home = Some(Arc::new(home));
                        room.notice = None;
                    }
                    Err(error) => room.notice = Some(error.to_string()),
                }
                room.laid = None;
                cx.notify();
            })
            .ok();
        }));
    }

    pub fn enter(&mut self, cx: &mut Context<Self>) {
        let Some(slug) = self.place.slug().map(str::to_owned) else {
            return;
        };
        let (desk, version) = (self.desk.clone(), self.version);
        let wanted = slug.clone();
        let read = cx.background_spawn(async move { Open::read(&desk, &wanted, version) });
        self.opening = Some(cx.spawn(async move |room, cx| {
            let open = read.await;
            room.update(cx, |room, cx| {
                if room.place.slug() != Some(&slug) {
                    return;
                }
                match open {
                    Ok(open) => room.open = Some(Arc::new(open)),
                    Err(error) => {
                        room.notice = Some(error.to_string());
                        room.go(Place::Home, cx);
                    }
                }
                room.laid = None;
                room.show(cx);
                cx.notify();
            })
            .ok();
        }));
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        let Place::Screen(slug, file) = self.place.clone() else {
            self.stage = None;
            self.usage = None;
            self.reviewing = false;
            self.chosen = None;
            return;
        };
        let Some(open) = self.open.clone() else {
            return;
        };
        let Some(blend) = &open.blend else { return };
        if open.screen(&file).is_none() {
            self.place = Place::Idea(slug);
            self.stage = None;
            return;
        }
        let place = self.desk.disk.place(&path::join(&[&blend.path, &file]));
        let Some(url) = self.desk.url(&place) else {
            return;
        };
        let device = self.device_shown();
        match &self.stage {
            Some(stage) => stage.update(cx, |stage, cx| stage.show(url, device, cx)),
            None => {
                let chrome = self.desk.chrome.clone();
                let stage = cx.new(|cx| Stage::new(chrome, url, device, cx));
                cx.subscribe(&stage, |room, _, said, cx| room.heard(said, cx))
                    .detach();
                self.stage = Some(stage);
            }
        }
        self.mark(cx);
        let (desk, version) = (self.desk.clone(), blend.version);
        let read = cx.background_spawn(async move {
            let usage = data::usage(&desk, &slug, version, &file);
            (file, usage)
        });
        cx.spawn(async move |room, cx| {
            let usage = read.await;
            room.update(cx, |room, cx| {
                room.usage = Some(usage);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn changed(&mut self, paths: &[String], window: &mut Window, cx: &mut Context<Self>) {
        self.read(cx);
        if let Some((editor, _)) = &self.editor {
            editor.update(cx, |editor, cx| editor.refresh(window, cx));
        }
        let Some(slug) = self.place.slug() else {
            return;
        };
        let inside = format!("{}/", path::idea(slug));
        if !paths.iter().any(|path| path.starts_with(&inside)) {
            return;
        }
        let shown = self
            .shown()
            .map(|(version, _)| format!("{}/", path::blend(slug, version)));
        let quiet = |path: &str| {
            [".md", "blend.json", "comentarios.json"]
                .iter()
                .any(|end| path.ends_with(end))
        };
        let redraw = shown.is_some_and(|shown| {
            paths
                .iter()
                .any(|path| path.starts_with(&shown) && !quiet(path))
        });
        if let Some(stage) = self.stage.clone().filter(|_| redraw) {
            stage.update(cx, |stage, cx| stage.reload(cx));
        }
        self.enter(cx);
    }

    pub fn refocus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    pub fn device_shown(&self) -> Device {
        let piece = self
            .open
            .as_ref()
            .is_some_and(|open| open.idea.kind == Kind::Piece);
        if piece { Device::Desktop } else { self.device }
    }

    pub fn shown(&self) -> Option<(u32, &Screen)> {
        let Place::Screen(_, file) = &self.place else {
            return None;
        };
        let open = self.open.as_ref()?;
        Some((open.blend.as_ref()?.version, open.screen(file)?))
    }

    pub fn trail(&self) -> Vec<Step> {
        let slug = self.place.slug().unwrap_or_default();
        let home = self.home.as_ref();
        let card = home.and_then(|home| home.card(slug));
        let screen = self.shown().map(|(_, screen)| screen);
        let names = Names {
            idea: card.map_or(slug, |card| &card.idea.name),
            project: home.and_then(|home| home.project(slug)),
            group: screen.map_or("", |screen| &screen.group),
            screen: screen.map_or("", |screen| &screen.label),
        };
        self.place.trail(&names)
    }

    pub fn search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let last = self.trail().pop();
        let scope = last
            .filter(|_| self.place != Place::Home)
            .map(|step| step.label);
        let picks = self.picks();
        let palette = cx.new(|cx| Palette::new(scope, picks, window, cx));
        let heard = cx.subscribe_in(&palette, window, |room, _, chosen, window, cx| {
            room.palette = None;
            room.focus.focus(window, cx);
            if let Chosen::Run(run) = chosen {
                room.run(run.clone(), cx);
            }
            cx.notify();
        });
        self.palette = Some((palette, heard));
        cx.notify();
    }

    fn picks(&self) -> Vec<Pick> {
        let mut picks = Vec::new();
        let slug = self.place.slug().unwrap_or_default().to_owned();
        if let Some((_, screen)) = self.shown() {
            let here = "Nesta tela";
            picks.extend([
                Pick::new(here, Glyph::Review, "Marcar áreas e comentar", Do::Review)
                    .note("Ctrl R"),
                Pick::new(here, Glyph::External, "Abrir no navegador", Do::Browser).note("Ctrl O"),
                Pick::new(here, Glyph::Desktop, "Ver no computador", Do::Desktop),
                Pick::new(here, Glyph::Tablet, "Ver no tablet", Do::Tablet),
                Pick::new(here, Glyph::Phone, "Ver no celular", Do::Phone),
            ]);
            let used = self.usage.iter().filter(|(file, _)| *file == screen.file);
            for (_, usage) in used {
                picks.extend(usage.colors.iter().map(|(name, value)| {
                    let copy = Do::Copy(format!("var({name})"));
                    Pick::new("Cores que ela usa", Glyph::System, name.clone(), copy)
                        .note(value.clone())
                }));
            }
        }
        if let Some(open) = &self.open {
            picks.extend(palette::leaves(&slug, "Nesta ideia"));
            let folder = Pick::new("Nesta ideia", Glyph::Folder, "Abrir a pasta", Do::Folder);
            picks.push(folder);
            for screen in open.blend.iter().flat_map(|blend| blend.live()) {
                let to = Do::Go(Place::Screen(slug.clone(), screen.file.clone()));
                picks.push(Pick::new("Telas", Glyph::Screen, screen.title.clone(), to));
            }
            picks.extend(open.heads.iter().map(|(version, title)| {
                let note = title.clone().unwrap_or_default();
                let run = Do::Version(*version);
                Pick::new("Versões", Glyph::Next, format!("v{version}"), run).note(note)
            }));
        }
        for card in self.home.iter().flat_map(|home| &home.cards) {
            let idea = &card.idea;
            let note = idea.versions.first().map(|version| format!("v{version}"));
            let to = Do::Go(Place::Idea(idea.slug.clone()));
            let pick = Pick::new("Ideias", Glyph::Idea, idea.name.clone(), to);
            picks.push(pick.note(note.unwrap_or_default()).far());
        }
        picks
    }

    fn run(&mut self, run: Do, cx: &mut Context<Self>) {
        match run {
            Do::Go(place) => self.go(place, cx),
            Do::Version(version) => self.pick(version, cx),
            Do::Phone => self.turn(Device::Mobile, cx),
            Do::Tablet => self.turn(Device::Tablet, cx),
            Do::Desktop => self.turn(Device::Desktop, cx),
            Do::Browser => self.browse(cx),
            Do::Review => self.review(true, cx),
            Do::Folder => {
                if let Some(slug) = self.place.slug() {
                    cx.open_with_system(&self.desk.disk.place(&path::idea(slug)));
                }
            }
            Do::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            Do::Create(name) => match self.desk.vault.create(&name, Kind::App) {
                Ok(idea) => {
                    self.read(cx);
                    self.go(Place::Idea(idea.slug), cx);
                }
                Err(error) => self.notice = Some(error.to_string()),
            },
        }
    }

    pub fn browse(&self, cx: &mut Context<Self>) {
        let Some((version, screen)) = self.shown() else {
            return;
        };
        let slug = self.place.slug().unwrap_or_default();
        let place = path::join(&[&path::blend(slug, version), &screen.file]);
        cx.open_with_system(&self.desk.disk.place(&place));
    }

    pub fn arrange(&mut self, columns: usize, rows: impl FnOnce(&Self) -> Vec<Row>) {
        if self.laid == Some(columns) {
            return;
        }
        let kept = self.list.logical_scroll_top();
        self.rows = Rc::new(rows(self));
        self.list.reset(self.rows.len());
        if kept.item_ix < self.rows.len() {
            self.list.scroll_to(kept);
        }
        self.laid = Some(columns);
    }
}

fn watch(desk: &Desk, window: &mut Window, cx: &mut Context<Room>) -> Task<()> {
    let watch = Watch::new(desk.disk.root());
    cx.spawn_in(window, async move |room, cx| {
        let Ok(mut watch) = watch else { return };
        loop {
            let heard = cx.background_spawn(async move {
                let paths = watch.next();
                (watch, paths)
            });
            let (back, paths) = heard.await;
            watch = back;
            let Some(paths) = paths else { return };
            if room
                .update_in(cx, |room, window, cx| room.changed(&paths, window, cx))
                .is_err()
            {
                return;
            }
        }
    })
}

impl Render for Room {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let corners = window_corner_radii(window, cx);
        let content = match self.place.clone() {
            Place::Home => self.home_page(window, cx),
            Place::Idea(_) => self.idea_page(window, cx),
            Place::Leaf(_, leaf) => self.leaf_page(leaf, window, cx),
            Place::Screen(..) => self.screen_page(window, cx),
        };
        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|room, _: &Search, window, cx| room.search(window, cx)))
            .on_action(cx.listener(|room, _: &Up, _, cx| match room.reviewing {
                true => room.review(false, cx),
                false => room.go(room.place.up(), cx),
            }))
            .on_action(cx.listener(|room, _: &Review, _, cx| {
                if room.stage.is_some() {
                    room.review(!room.reviewing, cx);
                }
            }))
            .on_action(cx.listener(|room, _: &Paste, _, cx| room.paste(cx)))
            .on_action(cx.listener(|room, _: &Browser, _, cx| room.browse(cx)))
            .on_action(cx.listener(|room, _: &ToggleSidebar, _, cx| {
                room.sidebar = !room.sidebar;
                cx.notify();
            }))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .bg(rgb(theme::PAPER))
            .text_color(rgb(theme::INK))
            .font(theme::font(theme::TEXT, FontWeight::NORMAL))
            .text_size(theme::size(14.))
            .child(header::bar(self, window, cx))
            .children(self.notice.clone().map(|notice| {
                div()
                    .px_4()
                    .py_2()
                    .bg(rgb(theme::ACCENT_SOFT))
                    .child(notice)
            }))
            .child(div().flex_1().min_h_0().child(content))
            .children(
                self.viewer
                    .as_ref()
                    .map(|(viewer, _)| div().absolute().inset_0().child(viewer.clone())),
            )
            .children(self.palette.as_ref().map(|(palette, _)| {
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .bg(rgba(theme::VEIL))
                    .flex()
                    .justify_center()
                    .items_start()
                    .pt(px(8.))
                    .child(palette.clone())
            }))
    }
}
