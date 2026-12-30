use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::board::Reference;

use super::glyph::Glyph;
use super::theme;
use crate::desk::Desk;

const SIDE: Pixels = px(300.);
const CONTEXT: &str = "Viewer";

actions!(viewer, [Shut, Next, Previous]);

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", Shut, Some(CONTEXT)),
        KeyBinding::new("right", Next, Some("Viewer && !Input")),
        KeyBinding::new("left", Previous, Some("Viewer && !Input")),
    ]);
}

pub enum Seen {
    Shut,
    Step(isize),
    Move(String),
    Trash,
}

impl EventEmitter<Seen> for Viewer {}

pub struct Viewer {
    desk: Desk,
    slug: String,
    pub reference: Reference,
    folders: Vec<String>,
    note: Entity<TextareaState>,
    typed: String,
    focus: FocusHandle,
    _typing: Subscription,
}

impl Viewer {
    pub fn new(
        desk: Desk,
        slug: String,
        reference: Reference,
        folders: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let typed = reference.note.clone().unwrap_or_default();
        let note = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 12)
                .placeholder("O que aproveitar desta imagem?")
                .default_value(typed.clone())
        });
        let typing = cx.subscribe(&note, |viewer, note, event, cx| {
            if matches!(event, InputEvent::Change) {
                viewer.typed = note.read(cx).value().to_string();
            }
        });
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            desk,
            slug,
            reference,
            folders,
            note,
            typed,
            focus,
            _typing: typing,
        }
    }

    fn file(&self) -> PathBuf {
        self.desk.disk.place(&self.reference.path)
    }

    fn mover(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let now = self.reference.folder.clone();
        let viewer = cx.entity();
        let mut places = vec![(String::new(), "Fora de pasta".to_owned())];
        places.extend(self.folders.iter().map(|name| (name.clone(), name.clone())));
        let label = if now.is_empty() {
            "Fora de pasta".to_owned()
        } else {
            now.clone()
        };
        Button::new("move")
            .small()
            .icon(Glyph::Folder)
            .label(label)
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, _| {
                let menu = menu.scrollable(true).max_h(px(320.)).min_w(px(200.));
                places.iter().fold(menu, |menu, (folder, label)| {
                    let (to, viewer) = (folder.clone(), viewer.clone());
                    menu.item(
                        PopupMenuItem::new(label.clone())
                            .checked(*folder == now)
                            .on_click(move |_, _, cx| {
                                viewer.update(cx, |_, cx| cx.emit(Seen::Move(to.clone())))
                            }),
                    )
                })
            })
    }
}

impl Drop for Viewer {
    fn drop(&mut self) {
        if self.typed.trim() != self.reference.note.as_deref().unwrap_or_default() {
            let _ = self
                .desk
                .vault
                .note_reference(&self.slug, &self.reference.id, &self.typed);
        }
    }
}

impl Render for Viewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let file = self.file();
        let link = self.reference.link.clone();
        let picture = div()
            .image_cache(retain_all(SharedString::from(self.reference.id.clone())))
            .id("picture")
            .flex_1()
            .min_w_0()
            .h_full()
            .p_6()
            .child(
                img(file.clone())
                    .size_full()
                    .object_fit(ObjectFit::ScaleDown),
            )
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Seen::Shut)));
        let side = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap_4()
            .w(SIDE)
            .h_full()
            .p_4()
            .bg(rgb(theme::PAPER))
            .border_l_1()
            .border_color(rgb(theme::LINE))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_semibold()
                            .child(self.reference.file.clone()),
                    )
                    .child(
                        Button::new("shut")
                            .ghost()
                            .small()
                            .icon(Glyph::Close)
                            .tooltip("Fechar (Esc)")
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Seen::Shut))),
                    ),
            )
            .child(Textarea::new(&self.note))
            .child(div().flex().child(self.mover(cx)))
            .children(link.map(|link| {
                let shown = link
                    .trim_start_matches("https://")
                    .trim_start_matches("http://")
                    .to_owned();
                div()
                    .id("link")
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .text_color(rgb(theme::ACCENT))
                    .child(Glyph::Link.icon(14., theme::ACCENT))
                    .child(div().min_w_0().truncate().child(shown))
                    .on_click(move |_, _, cx| cx.open_url(&link))
            }))
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        Button::new("open")
                            .ghost()
                            .small()
                            .icon(Glyph::External)
                            .label("Abrir o arquivo")
                            .on_click(move |_, _, cx| cx.open_with_system(&file)),
                    )
                    .child(
                        Button::new("trash")
                            .ghost()
                            .small()
                            .icon(Glyph::Trash)
                            .tooltip("Mandar para a lixeira do vault")
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Seen::Trash))),
                    ),
            );
        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &Shut, _, cx| cx.emit(Seen::Shut)))
            .on_action(cx.listener(|_, _: &Next, _, cx| cx.emit(Seen::Step(1))))
            .on_action(cx.listener(|_, _: &Previous, _, cx| cx.emit(Seen::Step(-1))))
            .occlude()
            .flex()
            .size_full()
            .bg(rgba(0x0F0D0BF2))
            .child(picture)
            .child(side)
    }
}
