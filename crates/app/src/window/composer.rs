use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::blend::comment::Mark;

use super::{parts, theme};

pub const WIDTH: Pixels = px(300.);
pub const CONTEXT: &str = "Composer";

actions!(composer, [Discard]);

pub fn bind(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Discard, Some(CONTEXT))]);
}

pub enum Written {
    Kept(String),
    Dropped,
}

impl EventEmitter<Written> for Composer {}

pub struct Composer {
    pub mark: Mark,
    text: Entity<TextareaState>,
    _typing: Subscription,
}

impl Composer {
    pub fn new(mark: Mark, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 7)
                .placeholder("O que corrigir aqui?")
        });
        text.update(cx, |text, cx| text.focus(window, cx));
        let typing = cx.subscribe(&text, |composer, _, event, cx| match event {
            InputEvent::PressEnter {
                secondary: true, ..
            } => composer.keep(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            mark,
            text,
            _typing: typing,
        }
    }

    fn keep(&mut self, cx: &mut Context<Self>) {
        let text = self.text.read(cx).value().trim().to_owned();
        if !text.is_empty() {
            cx.emit(Written::Kept(text));
        }
    }
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let under = match self.mark.target.text.as_str() {
            "" => self.mark.target.selector.clone(),
            text => format!("\"{text}\""),
        };
        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(|_, _: &Discard, _, cx| cx.emit(Written::Dropped)))
            .occlude()
            .flex()
            .flex_col()
            .gap_3()
            .w(WIDTH)
            .p_3()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(theme::OUTLINE))
            .bg(rgb(theme::PAPER))
            .shadow_xl()
            .child(parts::faint(under).truncate())
            .child(Textarea::new(&self.text))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(parts::faint("Ctrl Enter").text_size(theme::size(12.)))
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(
                                Button::new("drop")
                                    .ghost()
                                    .small()
                                    .label("Cancelar")
                                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Written::Dropped))),
                            )
                            .child(
                                Button::new("keep")
                                    .primary()
                                    .small()
                                    .label("Comentar")
                                    .on_click(cx.listener(|composer, _, _, cx| composer.keep(cx))),
                            ),
                    ),
            )
            .font_normal()
    }
}
