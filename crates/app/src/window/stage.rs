use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::*;
use image::Frame;
use mocha_core::Result;
use mocha_core::blend::comment::{Area, Mark};
use mocha_core::blend::device::Device;
use mocha_infra::chrome::{Beat, Chrome, Frames, Live, Press};
use smallvec::smallvec;

use super::composer::{self, Composer, Written};
use super::review::{self, Note, Said};
use super::theme;

const SETTLE: Duration = Duration::from_millis(140);
const NOTCH: Pixels = px(48.);
const GAP: f32 = 12.;
const LEAST: Pixels = px(8.);
const SHEET: Pixels = px(190.);

pub struct Stage {
    chrome: Chrome,
    url: String,
    device: Device,
    live: Option<Arc<Live>>,
    shown: Option<Arc<RenderImage>>,
    failed: Option<String>,
    room: Rc<Cell<Bounds<Pixels>>>,
    size: (u32, u32),
    over: bool,
    asleep: bool,
    focus: FocusHandle,
    opening: Option<Task<()>>,
    fitting: Option<Task<()>>,
    resting: Option<Task<()>>,
    reviewing: bool,
    notes: Vec<Note>,
    scroll: (f64, f64),
    drag: Option<(Point<Pixels>, Point<Pixels>)>,
    draft: Option<(Entity<Composer>, Subscription)>,
    wanted: Option<Area>,
}

impl EventEmitter<Said> for Stage {}

impl Stage {
    pub fn new(chrome: Chrome, url: String, device: Device, cx: &mut Context<Self>) -> Self {
        Self {
            chrome,
            url,
            device,
            live: None,
            shown: None,
            failed: None,
            room: Rc::default(),
            size: device.size(),
            over: false,
            asleep: false,
            focus: cx.focus_handle(),
            opening: None,
            fitting: None,
            resting: None,
            reviewing: false,
            notes: Vec::new(),
            scroll: (0., 0.),
            drag: None,
            draft: None,
            wanted: None,
        }
    }

    pub fn show(&mut self, url: String, device: Device, cx: &mut Context<Self>) {
        if self.url == url && self.device == device {
            return;
        }
        self.url = url;
        self.device = device;
        self.open(cx);
    }

    pub fn open(&mut self, cx: &mut Context<Self>) {
        let room = self.room.get().size;
        if room.width < px(1.) || room.height < px(1.) {
            return;
        }
        self.size = wanted(self.device, room);
        self.live = None;
        self.asleep = false;
        self.failed = None;
        self.scroll = (0., 0.);
        self.drag = None;
        self.draft = None;
        let (chrome, url, size) = (self.chrome.clone(), self.url.clone(), self.size);
        let opened = cx.background_spawn(async move { chrome.live(&url, size) });
        self.opening = Some(cx.spawn(async move |stage, cx| match opened.await {
            Ok((live, frames)) => {
                let live = Arc::new(live);
                let kept = live.clone();
                let ready = stage.update(cx, |stage, cx| {
                    stage.live = Some(kept);
                    if let Some(area) = stage.wanted.take() {
                        stage.reveal(area, cx);
                    }
                    if !stage.over {
                        stage.rest(cx);
                    }
                });
                if ready.is_ok() {
                    follow(frames, stage, cx).await;
                }
            }
            Err(error) => {
                stage
                    .update(cx, |stage, cx| {
                        stage.failed = Some(error.to_string());
                        cx.notify();
                    })
                    .ok();
            }
        }));
        cx.notify();
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.asleep = false;
        self.act(|live| live.resume().and_then(|()| live.reload()), cx);
        if !self.over {
            self.rest(cx);
        }
    }

    fn fit(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.live.is_none() {
            if self.opening.is_none() {
                self.open(cx);
            }
            return;
        }
        let size = wanted(self.device, self.room.get().size);
        if size == self.size {
            return;
        }
        self.fitting = Some(cx.spawn(async move |stage, cx| {
            cx.background_executor().timer(SETTLE).await;
            stage
                .update(cx, |stage, cx| {
                    stage.size = size;
                    stage.asleep = false;
                    if let Some(live) = stage.live.clone() {
                        cx.background_spawn(async move {
                            live.resize(size).and_then(|()| live.resume())
                        })
                        .detach();
                        if !stage.over {
                            stage.rest(cx);
                        }
                    }
                })
                .ok();
        }));
    }

    fn act(&mut self, run: impl FnOnce(&Live) -> Result<()>, cx: &mut Context<Self>) {
        let lost = self.live.as_ref().is_some_and(|live| run(live).is_err());
        if lost {
            self.open(cx);
        }
    }

    pub fn annotate(&mut self, on: bool, notes: Vec<Note>, cx: &mut Context<Self>) {
        self.reviewing = on;
        self.notes = notes;
        if !on {
            self.drag = None;
            self.draft = None;
        }
        cx.notify();
    }

    pub fn reveal(&mut self, area: Area, cx: &mut Context<Self>) {
        let Some(live) = self.live.clone() else {
            self.wanted = Some(area);
            return;
        };
        self.asleep = false;
        let shown = cx.background_spawn(async move {
            live.resume()?;
            live.reveal(&area)
        });
        self.resting = Some(cx.spawn(async move |stage, cx| {
            shown.await.ok();
            stage
                .update(cx, |stage, cx| {
                    if !stage.over {
                        stage.rest(cx);
                    }
                })
                .ok();
        }));
    }

    fn release(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((from, to)) = self.drag else { return };
        let area = Bounds::from_corners(from.min(&to), from.max(&to));
        if area.size.width < LEAST || area.size.height < LEAST {
            self.drag = None;
            cx.notify();
            return;
        }
        let Some(live) = self.live.clone() else {
            return;
        };
        let ((left, top), (right, bottom)) =
            (self.point(area.origin), self.point(area.bottom_right()));
        let measured =
            cx.background_spawn(async move { live.measure(left, top, right - left, bottom - top) });
        cx.spawn_in(window, async move |stage, cx| {
            let mark = measured.await;
            stage
                .update_in(cx, |stage, window, cx| {
                    stage.drag = None;
                    match mark {
                        Ok(mark) => stage.write(mark, window, cx),
                        Err(error) => stage.failed = Some(error.to_string()),
                    }
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }

    fn write(&mut self, mark: Mark, window: &mut Window, cx: &mut Context<Self>) {
        let composer = cx.new(|cx| Composer::new(mark, window, cx));
        let heard = cx.subscribe_in(&composer, window, |stage, composer, written, window, cx| {
            if let Written::Kept(text) = written {
                let mark = composer.read(cx).mark.clone();
                cx.emit(Said::Comment(mark, text.clone()));
            }
            stage.draft = None;
            stage.focus.focus(window, cx);
            cx.notify();
        });
        self.draft = Some((composer, heard));
    }

    fn spot(&self, area: &Area) -> Bounds<Pixels> {
        let frame = self.frame();
        let scale = f32::from(frame.size.width) / self.size.0.max(1) as f32;
        let from = if area.fixed == Some(true) {
            (0., 0.)
        } else {
            self.scroll
        };
        let side = |number: &serde_json::Number, from: f64| {
            px((number.as_f64().unwrap_or(0.) - from) as f32 * scale)
        };
        Bounds::new(
            point(side(&area.x, from.0), side(&area.y, from.1)),
            size(side(&area.width, 0.), side(&area.height, 0.)),
        )
    }

    fn layer(&self, cx: &mut Context<Self>) -> Div {
        let (frame, room) = (self.frame(), self.room.get());
        let notes = self.notes.iter().map(|note| {
            let spot = self.spot(&note.area);
            let id = note.id.clone();
            let badge = review::badge(note.number, true).absolute();
            let inner = |side: Pixels| if side < px(11.) { px(2.) } else { px(-12.) };
            boxed(spot, note.chosen)
                .id(SharedString::from(note.id.clone()))
                .cursor_pointer()
                .child(badge.left(inner(spot.origin.x)).top(inner(spot.origin.y)))
                .tooltip({
                    let text = note.text.clone();
                    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
                })
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(Said::Choose(id.clone()))))
        });
        let notes: Vec<_> = notes.collect();
        let drag = self.drag.map(|(from, to)| {
            let area = Bounds::from_corners(from.min(&to), from.max(&to));
            boxed(Bounds::new(area.origin - frame.origin, area.size), true)
        });
        let draft = self
            .draft
            .as_ref()
            .map(|(composer, _)| boxed(self.spot(&composer.read(cx).mark.area), true));
        let origin = frame.origin - room.origin;
        div()
            .absolute()
            .left(origin.x)
            .top(origin.y)
            .w(frame.size.width)
            .h(frame.size.height)
            .overflow_hidden()
            .children(notes)
            .children(drag)
            .children(draft)
    }

    fn sheet(&self, cx: &App) -> Option<Div> {
        let (composer, _) = self.draft.as_ref()?;
        let spot = self.spot(&composer.read(cx).mark.area);
        let (frame, room) = (self.frame(), self.room.get());
        let origin = frame.origin - room.origin + spot.origin;
        let below = origin.y + spot.size.height + px(10.);
        let left = origin
            .x
            .min(room.size.width - composer::WIDTH - px(10.))
            .max(px(10.));
        let place = div().absolute().left(left).child(composer.clone());
        Some(if below + SHEET < room.size.height {
            place.top(below)
        } else {
            place.top((origin.y - SHEET - px(10.)).max(px(10.)))
        })
    }

    fn hovered(&mut self, over: bool, cx: &mut Context<Self>) {
        self.over = over;
        if over {
            self.resting = None;
            self.asleep = false;
            self.act(Live::resume, cx);
        } else {
            self.rest(cx);
        }
    }

    fn paint(&mut self, picture: Arc<RenderImage>, cx: &mut Context<Self>) {
        if let Some(old) = self.shown.replace(picture) {
            cx.drop_image(old, None);
        }
        cx.notify();
    }

    fn rest(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live.clone() else {
            return;
        };
        let ended = live.clone();
        let ended = cx.background_spawn(async move { ended.finish() });
        self.resting = Some(cx.spawn(async move |stage, cx| {
            ended.await.ok();
            let quiet = |stage: &mut Stage, _: &mut Context<Stage>| {
                stage.asleep = !stage.over;
                stage.asleep
            };
            if !stage.update(cx, quiet).unwrap_or(false) {
                return;
            }
            let last = cx
                .background_spawn(async move { decode(&live.pause().ok()?) })
                .await;
            let show = |stage: &mut Stage, cx: &mut Context<Stage>| {
                if let Some(last) = last.filter(|_| stage.asleep) {
                    stage.paint(last, cx);
                }
            };
            stage.update(cx, show).ok();
        }));
    }

    fn frame(&self) -> Bounds<Pixels> {
        placed(self.room.get(), self.size, self.device)
    }

    fn point(&self, at: Point<Pixels>) -> (f64, f64) {
        let frame = self.frame();
        let scale = f64::from(self.size.0) / f64::from(f32::from(frame.size.width).max(1.));
        let side = |side: Pixels| f64::from(f32::from(side)) * scale;
        (side(at.x - frame.origin.x), side(at.y - frame.origin.y))
    }

    fn typed(&mut self, stroke: &Keystroke, cx: &mut Context<Self>) {
        let plain =
            !stroke.modifiers.control && !stroke.modifiers.alt && !stroke.modifiers.platform;
        let named = match stroke.key.as_str() {
            "enter" => "Enter",
            "backspace" => "Backspace",
            "delete" => "Delete",
            "tab" => "Tab",
            "up" => "ArrowUp",
            "down" => "ArrowDown",
            "left" => "ArrowLeft",
            "right" => "ArrowRight",
            "home" => "Home",
            _ => "",
        };
        if !named.is_empty() {
            self.act(|live| live.key(named), cx);
        } else if let Some(text) = stroke.key_char.clone().filter(|_| plain) {
            self.act(|live| live.write(&text), cx);
        }
    }
}

async fn follow(mut frames: Frames, stage: WeakEntity<Stage>, cx: &mut AsyncApp) {
    loop {
        let read = cx.background_spawn(async move {
            let seen = frames.next().ok().and_then(|beat| match beat {
                Beat::Frame(jpeg) => decode(&jpeg).map(Seen::Picture),
                Beat::Scroll(x, y) => Some(Seen::Scroll((x, y))),
            });
            (frames, seen)
        });
        let (back, seen) = read.await;
        frames = back;
        let Some(seen) = seen else { return };
        let shown = stage.update(cx, |stage, cx| {
            match seen {
                Seen::Scroll(scroll) => stage.scroll = scroll,
                Seen::Picture(picture) if stage.asleep => drop(picture),
                Seen::Picture(picture) => stage.paint(picture, cx),
            }
            cx.notify();
        });
        if shown.is_err() {
            return;
        }
    }
}

fn boxed(spot: Bounds<Pixels>, strong: bool) -> Div {
    let back = rgb(theme::ACCENT).alpha(if strong { 0.16 } else { 0.06 });
    div()
        .absolute()
        .left(spot.origin.x)
        .top(spot.origin.y)
        .w(spot.size.width)
        .h(spot.size.height)
        .rounded(px(4.))
        .border_2()
        .border_color(rgb(theme::ACCENT).alpha(if strong { 1. } else { 0.7 }))
        .bg(back)
}

enum Seen {
    Picture(Arc<RenderImage>),
    Scroll((f64, f64)),
}

fn decode(jpeg: &[u8]) -> Option<Arc<RenderImage>> {
    let mut picture = image::load_from_memory(jpeg).ok()?.into_rgba8();
    for pixel in picture.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(smallvec![Frame::new(picture)])))
}

fn wanted(device: Device, room: Size<Pixels>) -> (u32, u32) {
    let (width, height) = device.size();
    if device != Device::Desktop {
        return (width, height);
    }
    let (across, down) = (
        f32::from(room.width).max(1.),
        f32::from(room.height).max(1.),
    );
    let wide = (width as f32).max(across);
    (wide as u32, (wide * down / across) as u32)
}

fn placed(room: Bounds<Pixels>, size: (u32, u32), device: Device) -> Bounds<Pixels> {
    if device == Device::Desktop {
        return room;
    }
    let (width, height) = (size.0 as f32, size.1 as f32);
    let (across, down) = (f32::from(room.size.width), f32::from(room.size.height));
    let scale = ((across - 2. * GAP) / width)
        .min((down - 2. * GAP) / height)
        .clamp(0.05, 1.);
    let inner = gpui_kit::size(px(width * scale), px(height * scale));
    let left = room.origin.x + (room.size.width - inner.width) / 2.;
    let top = room.origin.y + (room.size.height - inner.height) / 2.;
    Bounds::new(point(left, top), inner)
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (room, stage) = (self.room.clone(), cx.entity());
        let measure = canvas(
            move |bounds, window, _| {
                if room.replace(bounds) != bounds {
                    window.on_next_frame(move |_, cx| stage.update(cx, Stage::fit));
                }
            },
            |_, (), _, _| {},
        );
        let (room, frame) = (self.room.get(), self.frame());
        let waiting = self.shown.is_none() && self.failed.is_none();
        div()
            .id("stage")
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(theme::LINE))
            .bg(rgb(theme::DESK))
            .track_focus(&self.focus)
            .key_context("Stage")
            .child(measure.absolute().size_full())
            .children(self.shown.clone().map(|picture| {
                let origin = frame.origin - room.origin;
                img(picture)
                    .absolute()
                    .left(origin.x)
                    .top(origin.y)
                    .w(frame.size.width)
                    .h(frame.size.height)
                    .object_fit(ObjectFit::Fill)
                    .rounded(px(if self.device == Device::Desktop {
                        9.
                    } else {
                        14.
                    }))
            }))
            .when(waiting, |this| {
                this.child(
                    div()
                        .absolute()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Spinner::new()),
                )
            })
            .children(self.failed.clone().map(|why| {
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_8()
                    .text_color(rgb(theme::FADED))
                    .child(why)
            }))
            .on_hover(cx.listener(|stage, over: &bool, _, cx| stage.hovered(*over, cx)))
            .when(self.reviewing, |this| {
                this.child(self.layer(cx)).cursor_crosshair()
            })
            .children(self.sheet(cx))
            .on_mouse_move(cx.listener(|stage, event: &MouseMoveEvent, _, cx| {
                if stage.reviewing {
                    if let Some((_, to)) = stage.drag.as_mut().filter(|_| event.dragging()) {
                        *to = event.position;
                        cx.notify();
                    }
                    return;
                }
                let (x, y) = stage.point(event.position);
                stage.act(|live| live.hover(x, y), cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|stage, event: &MouseDownEvent, window, cx| {
                    if stage.reviewing {
                        if stage.draft.is_none() {
                            stage.focus.focus(window, cx);
                            stage.drag = Some((event.position, event.position));
                            cx.notify();
                        }
                        return;
                    }
                    stage.focus.focus(window, cx);
                    let (x, y) = stage.point(event.position);
                    stage.act(|live| live.click(Press::Down, x, y), cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|stage, event: &MouseUpEvent, window, cx| {
                    if stage.reviewing {
                        return stage.release(window, cx);
                    }
                    let (x, y) = stage.point(event.position);
                    stage.act(|live| live.click(Press::Up, x, y), cx);
                }),
            )
            .on_scroll(cx.listener(|stage, event: &ScrollEvent, _, cx| {
                let (x, y) = stage.point(event.position);
                let delta = event.delta.pixel_delta(NOTCH);
                let side = |side: Pixels| -f64::from(f32::from(side));
                stage.act(|live| live.scroll(x, y, side(delta.x), side(delta.y)), cx);
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(|stage, event: &KeyDownEvent, _, cx| {
                stage.typed(&event.keystroke, cx);
            }))
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    fn room(width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(
            point(px(10.), px(20.)),
            gpui_kit::size(px(width), px(height)),
        )
    }

    #[test]
    fn a_desktop_screen_fills_the_room() {
        let size = wanted(Device::Desktop, room(720., 450.).size);
        assert_eq!(size, (1440, 900));
        assert_eq!(wanted(Device::Desktop, room(1800., 900.).size), (1800, 900));
        assert_eq!(
            placed(room(720., 450.), size, Device::Desktop),
            room(720., 450.)
        );
    }

    #[test]
    fn a_phone_stands_in_the_middle() {
        let frame = placed(
            room(800., 446.),
            wanted(Device::Mobile, room(800., 446.).size),
            Device::Mobile,
        );
        assert_eq!(frame.size.height, px(422.));
        assert_eq!(frame.center().x, px(410.));
    }
}
