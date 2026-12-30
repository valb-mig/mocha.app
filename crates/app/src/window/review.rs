use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::Result;
use mocha_core::blend::comment::{Area, Comment, Mark};
use mocha_core::blend::device::Device;

use super::data::Open;
use super::glyph::Glyph;
use super::place::Place;
use super::room::Room;
use super::{parts, theme};

pub const SIDE: Pixels = px(288.);

#[derive(Clone)]
pub struct Note {
    pub id: String,
    pub number: usize,
    pub area: Area,
    pub text: String,
    pub chosen: bool,
}

pub enum Said {
    Comment(Mark, String),
    Choose(String),
}

pub fn badge(number: usize, open: bool) -> Div {
    let (back, ink) = if open {
        (theme::FILL, theme::ON_FILL)
    } else {
        (theme::HOVER, theme::FADED)
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(22.))
        .rounded_full()
        .bg(rgb(back))
        .text_size(theme::size(12.))
        .font_bold()
        .text_color(rgb(ink))
        .child(number.to_string())
}

impl Room {
    pub fn review(&mut self, on: bool, cx: &mut Context<Self>) {
        self.reviewing = on;
        if !on {
            self.chosen = None;
        }
        self.mark(cx);
        cx.notify();
    }

    pub fn mark(&mut self, cx: &mut Context<Self>) {
        let Some(stage) = self.stage.clone() else {
            return;
        };
        let notes = self.marks();
        let on = self.reviewing;
        stage.update(cx, |stage, cx| stage.annotate(on, notes, cx));
    }

    fn marks(&self) -> Vec<Note> {
        let (Some(open), Some((_, screen))) = (&self.open, self.shown()) else {
            return Vec::new();
        };
        let device = self.device_shown();
        let here = open
            .comments
            .iter()
            .enumerate()
            .filter(|(_, one)| one.open() && one.screen == screen.file && one.device == device);
        here.map(|(index, one)| Note {
            id: one.id.clone(),
            number: index + 1,
            area: one.area.clone(),
            text: one.text.clone(),
            chosen: self.chosen.as_ref() == Some(&one.id),
        })
        .collect()
    }

    pub fn heard(&mut self, said: &Said, cx: &mut Context<Self>) {
        match said {
            Said::Choose(id) => self.choose(id, cx),
            Said::Comment(mark, text) => {
                let device = self.device_shown();
                let Some((version, screen)) = self.shown() else {
                    return;
                };
                let (slug, file) = (self.place.slug().unwrap_or_default(), screen.file.clone());
                let place = (file.as_str(), device);
                let kept = self
                    .desk
                    .vault
                    .add_comment(slug, version, place, mark.clone(), text);
                self.settle(kept.map(drop), cx);
            }
        }
    }

    pub fn choose(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(open) = self.open.clone() else {
            return;
        };
        let Some(comment) = open.comments.iter().find(|one| one.id == id) else {
            return;
        };
        self.chosen = Some(id.to_owned());
        self.reviewing = true;
        self.device = comment.device;
        self.go(
            Place::Screen(open.idea.slug.clone(), comment.screen.clone()),
            cx,
        );
        self.mark(cx);
        if let Some(stage) = &self.stage {
            stage.update(cx, |stage, cx| stage.reveal(comment.area.clone(), cx));
        }
    }

    pub fn settle(&mut self, done: Result<()>, cx: &mut Context<Self>) {
        match done {
            Ok(()) => self.enter(cx),
            Err(error) => self.notice = Some(error.to_string()),
        }
        cx.notify();
    }

    fn change(&mut self, id: &str, change: Change, cx: &mut Context<Self>) {
        let Some(version) = self.open.as_ref().and_then(|open| open.blend.as_ref()) else {
            return;
        };
        let (version, slug) = (version.version, self.place.slug().unwrap_or_default());
        let vault = &self.desk.vault;
        let done = match change {
            Change::Resolve => vault.resolve(slug, version, id, "").map(drop),
            Change::Reopen => vault.reopen(slug, version, id),
            Change::Drop => vault.drop_comment(slug, version, id),
        };
        self.settle(done, cx);
    }

    pub fn comments_panel(&self, open: &Open, cx: &mut Context<Self>) -> AnyElement {
        let here = self
            .shown()
            .map(|(_, screen)| screen.file.as_str())
            .unwrap_or_default();
        let mut listed: Vec<(usize, &Comment)> = open.comments.iter().enumerate().collect();
        listed.sort_by_key(|(index, one)| (one.screen != here, !one.open(), *index));
        let mut last: Option<&str> = None;
        let mut lines = Vec::new();
        for (index, comment) in &listed {
            if last != Some(&comment.screen) {
                let named = open
                    .screen(&comment.screen)
                    .map(|screen| screen.title.clone());
                let title = named.unwrap_or_else(|| comment.screen.clone());
                lines.push(
                    div()
                        .pt_3()
                        .pb_1()
                        .child(parts::faint(title).truncate())
                        .into_any_element(),
                );
                last = Some(&comment.screen);
            }
            lines.push(self.comment_line(*index, comment, cx));
        }
        let waiting = open.waiting().count();
        let note = (waiting > 0).then(|| format!("{waiting} em aberto"));
        let hint = "Arraste sobre a tela para marcar uma área e escreva o que corrigir. O agente lê o comentário junto com o que está embaixo dele.";
        div()
            .id("comments")
            .flex()
            .flex_col()
            .flex_none()
            .w(SIDE)
            .h_full()
            .overflow_y_scroll()
            .pt_4()
            .pr_4()
            .pb_6()
            .child(parts::title("Comentários", note))
            .when(lines.is_empty(), |this| {
                this.child(parts::faint(hint).pt_3())
            })
            .children(lines)
            .into_any_element()
    }

    fn comment_line(&self, index: usize, comment: &Comment, cx: &mut Context<Self>) -> AnyElement {
        let open = comment.open();
        let device = match comment.device {
            Device::Desktop => "computador",
            Device::Tablet => "tablet",
            Device::Mobile => "celular",
        };
        let note = format!("{device}, {}", parts::ago(&comment.created_at));
        let chosen = self.chosen.as_ref() == Some(&comment.id);
        let group = SharedString::from(format!("comment {}", comment.id));
        let button = |name: &'static str, glyph: Glyph, change: Change, cx: &mut Context<Self>| {
            let id = comment.id.clone();
            Button::new(name)
                .ghost()
                .xsmall()
                .icon(glyph)
                .tooltip(name)
                .on_click(cx.listener(move |room, _, _, cx| {
                    cx.stop_propagation();
                    room.change(&id, change, cx);
                }))
        };
        let toggle = if open {
            button("Resolver", Glyph::Check, Change::Resolve, cx)
        } else {
            button("Reabrir", Glyph::Undo, Change::Reopen, cx)
        };
        let remove = button("Excluir", Glyph::Trash, Change::Drop, cx);
        let id = comment.id.clone();
        div()
            .id(group.clone())
            .group(group.clone())
            .flex()
            .gap_3()
            .p_2()
            .rounded(px(6.))
            .cursor_pointer()
            .when(chosen, |this| this.bg(rgb(theme::HOVER)))
            .hover(|style| style.bg(rgb(theme::HOVER)))
            .child(badge(index + 1, open))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .when(!open, |this| this.text_color(rgb(theme::FADED)))
                            .child(comment.text.clone()),
                    )
                    .children(comment.answer.clone().map(|answer| {
                        div()
                            .pl_2()
                            .border_l_2()
                            .border_color(rgb(theme::LINE))
                            .text_color(rgb(theme::GRAPHITE))
                            .child(answer)
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .h(px(24.))
                            .child(parts::faint(note))
                            .child(
                                div()
                                    .flex()
                                    .invisible()
                                    .group_hover(group, |style| style.visible())
                                    .child(toggle)
                                    .child(remove),
                            ),
                    ),
            )
            .on_click(cx.listener(move |room, _, _, cx| room.choose(&id, cx)))
            .into_any_element()
    }
}

#[derive(Clone, Copy)]
enum Change {
    Resolve,
    Reopen,
    Drop,
}
