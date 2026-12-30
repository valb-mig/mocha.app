use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::path;

use super::data::Open;
use super::editor::{Edited, Editor};
use super::glyph::Glyph;
use super::leaf::prose;
use super::room::Room;
use super::theme;

const TEXT: Pixels = px(760.);

impl Room {
    pub fn briefing(&self, open: &Open, cx: &mut Context<Self>) -> Div {
        let editing = self.editor.as_ref().map(|(editor, _)| editor.clone());
        let title = editing.as_ref().map(|editor| editor.read(cx).title.clone());
        let mut topics: Vec<AnyElement> = Vec::new();
        let mut placed = false;
        for (name, body) in &open.briefing {
            if title.as_ref() == Some(name) {
                placed = true;
                topics.extend(editing.clone().map(IntoElement::into_any_element));
            } else {
                topics.push(self.topic(open, name, body, cx));
            }
        }
        if !placed {
            topics.extend(editing.map(IntoElement::into_any_element));
        }
        div()
            .max_w(TEXT)
            .flex()
            .flex_col()
            .gap_8()
            .children(topics)
            .child(
                div().flex().child(
                    Button::new("topic")
                        .ghost()
                        .small()
                        .icon(Glyph::Plus)
                        .label("Novo tópico")
                        .on_click(cx.listener(|room, _, window, cx| room.add_topic(window, cx))),
                ),
            )
    }

    fn topic(&self, open: &Open, title: &str, body: &str, cx: &mut Context<Self>) -> AnyElement {
        let place = self.desk.disk.place(&path::briefing(&open.idea.slug));
        let id = SharedString::from(format!("topic {title}"));
        let (edited, doubled, dropped) = (title.to_owned(), title.to_owned(), title.to_owned());
        let empty = body.trim().is_empty();
        div()
            .id(id.clone())
            .group(id.clone())
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::size(24.))
                            .font_bold()
                            .child(title.to_owned()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .invisible()
                            .group_hover(id.clone(), |style| style.visible())
                            .child(
                                Button::new("edit")
                                    .ghost()
                                    .small()
                                    .icon(Glyph::Edit)
                                    .label("Editar")
                                    .tooltip("Ou clique duas vezes no texto")
                                    .on_click(cx.listener(move |room, _, window, cx| {
                                        room.edit(edited.clone(), false, window, cx);
                                    })),
                            )
                            .child(
                                Button::new("trash")
                                    .ghost()
                                    .small()
                                    .icon(Glyph::Trash)
                                    .tooltip("Mandar para a lixeira do vault")
                                    .on_click(cx.listener(move |room, _, _, cx| {
                                        room.trash_topic(&dropped, cx);
                                    })),
                            ),
                    ),
            )
            .child(if empty {
                div()
                    .cursor_text()
                    .text_color(rgb(theme::FADED))
                    .child("Vazio. Clique para escrever.")
            } else {
                prose(SharedString::from(format!("body {title}")), body, &place)
            })
            .on_click(cx.listener(move |room, event: &ClickEvent, window, cx| {
                if empty || event.click_count() == 2 {
                    room.edit(doubled.clone(), false, window, cx);
                }
            }))
            .into_any_element()
    }

    fn edit(&mut self, title: String, fresh: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(slug) = self.place.slug().map(str::to_owned) else {
            return;
        };
        self.editor = None;
        let desk = self.desk.clone();
        let editor = cx.new(|cx| Editor::new(desk, slug, title, fresh, window, cx));
        let heard = cx.subscribe_in(&editor, window, |room, _, edited, window, cx| {
            if matches!(edited, Edited::Done) {
                room.editor = None;
                room.refocus(window, cx);
            }
            room.enter(cx);
        });
        self.editor = Some((editor, heard));
        cx.notify();
    }

    fn add_topic(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(slug) = self.place.slug().map(str::to_owned) else {
            return;
        };
        match self.desk.vault.new_topic(&slug) {
            Ok(topic) => {
                self.edit(topic.title, true, window, cx);
                let page = self.page.clone();
                window.on_next_frame(move |window, _| {
                    page.scroll_to_bottom();
                    window.refresh();
                });
            }
            Err(error) => self.notice = Some(error.to_string()),
        }
        self.enter(cx);
    }

    fn trash_topic(&mut self, title: &str, cx: &mut Context<Self>) {
        let slug = self.place.slug().unwrap_or_default();
        if let Err(error) = self.desk.vault.trash_topic(slug, title) {
            self.notice = Some(error.to_string());
        }
        self.enter(cx);
    }
}
