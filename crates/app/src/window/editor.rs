use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::{Result, path};

use super::glyph::Glyph;
use super::{parts, theme};
use crate::desk::Desk;

const PAUSE: Duration = Duration::from_millis(500);
const CONTEXT: &str = "Editor";

actions!(editor, [Finish]);

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", Finish, Some(CONTEXT)),
        KeyBinding::new("ctrl-enter", Finish, Some(CONTEXT)),
    ]);
}

pub enum Edited {
    Done,
    Changed,
}

impl EventEmitter<Edited> for Editor {}

#[derive(Debug, PartialEq, Eq)]
enum State {
    Saved,
    Typing,
    Clash(String),
    Failed(String),
}

pub struct Editor {
    desk: Desk,
    slug: String,
    pub title: String,
    name: Entity<InputState>,
    body: Entity<TextareaState>,
    base: String,
    typed: String,
    state: State,
    saving: Option<Task<()>>,
    _heard: [Subscription; 2],
}

impl Editor {
    pub fn new(
        desk: Desk,
        slug: String,
        title: String,
        fresh: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let base = desk
            .vault
            .text(&path::topic(&slug, &title))
            .unwrap_or_default();
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Título")
                .default_value(title.clone())
        });
        let body = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(8, 400)
                .placeholder("Conte do seu jeito: o que é, para quem, o que incomoda hoje, de que apps você gosta.")
                .default_value(base.clone())
        });
        if fresh {
            name.update(cx, |name, cx| {
                name.focus(window, cx);
                name.select_all(window, cx);
            });
        } else {
            body.update(cx, |body, cx| body.focus(window, cx));
        }
        let naming = cx.subscribe_in(&name, window, |editor, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => {
                editor.rename(cx);
                editor.body.update(cx, |body, cx| body.focus(window, cx));
            }
            InputEvent::Blur => editor.rename(cx),
            _ => {}
        });
        let typing = cx.subscribe(&body, |editor, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                editor.changed(cx);
            }
        });
        Self {
            desk,
            slug,
            title,
            name,
            body,
            typed: base.clone(),
            base,
            state: State::Saved,
            saving: None,
            _heard: [naming, typing],
        }
    }

    fn place(&self) -> String {
        path::topic(&self.slug, &self.title)
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.typed = self.body.read(cx).value().to_string();
        if self.typed == self.base || matches!(self.state, State::Clash(_)) {
            return;
        }
        self.state = State::Typing;
        self.saving = Some(cx.spawn(async move |editor, cx| {
            cx.background_executor().timer(PAUSE).await;
            editor
                .update(cx, |editor, cx| {
                    editor.save();
                    cx.notify();
                })
                .ok();
        }));
        cx.notify();
    }

    fn save(&mut self) {
        if self.typed == self.base || matches!(self.state, State::Clash(_)) {
            return;
        }
        let disk = self.desk.vault.text(&self.place()).unwrap_or_default();
        self.state = match weigh(&self.base, &disk, &self.typed) {
            Weigh::Same => State::Saved,
            Weigh::Clash => State::Clash(disk),
            Weigh::Write => match self.write() {
                Ok(()) => State::Saved,
                Err(error) => State::Failed(error.to_string()),
            },
        };
    }

    fn write(&mut self) -> Result<()> {
        self.desk
            .vault
            .write_topic(&self.slug, &self.title, &self.typed)?;
        self.base.clone_from(&self.typed);
        Ok(())
    }

    fn rename(&mut self, cx: &mut Context<Self>) {
        let wanted = self.name.read(cx).value().trim().to_owned();
        if wanted.is_empty() || wanted == self.title {
            return;
        }
        self.save();
        match self
            .desk
            .vault
            .rename_topic(&self.slug, &self.title, &wanted)
        {
            Ok(title) => self.title = title,
            Err(error) => self.state = State::Failed(error.to_string()),
        }
        cx.emit(Edited::Changed);
        cx.notify();
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        self.rename(cx);
        self.save();
        if self.state == State::Saved {
            cx.emit(Edited::Done);
        }
        cx.notify();
    }

    pub fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(disk) = self.desk.vault.text(&self.place()) else {
            return;
        };
        if disk == self.base {
            return;
        }
        if self.typed == self.base {
            self.take(disk, window, cx);
        } else if disk != self.typed {
            self.saving = None;
            self.state = State::Clash(disk);
            cx.notify();
        }
    }

    fn take(&mut self, disk: String, window: &mut Window, cx: &mut Context<Self>) {
        self.base.clone_from(&disk);
        self.typed.clone_from(&disk);
        self.state = State::Saved;
        self.body
            .update(cx, |body, cx| body.set_value(disk, window, cx));
        cx.notify();
    }

    fn keep(&mut self, cx: &mut Context<Self>) {
        self.state = match self.write() {
            Ok(()) => State::Saved,
            Err(error) => State::Failed(error.to_string()),
        };
        cx.notify();
    }

    fn pasted(
        &mut self,
        clip: &ClipboardItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut found = false;
        for entry in clip.entries() {
            match entry {
                ClipboardEntry::Image(image) => {
                    let name = format!("colada.{}", image.format.extension());
                    self.attach(&name, &image.bytes, window, cx);
                    found = true;
                }
                ClipboardEntry::ExternalPaths(paths) => {
                    found |= self.dropped(paths.paths(), window, cx);
                }
                ClipboardEntry::String(_) => {}
            }
        }
        found
    }

    fn dropped(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) -> bool {
        let mut found = false;
        for file in paths {
            let name = file
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            if !path::is_image(&name) {
                continue;
            }
            match std::fs::read(file) {
                Ok(data) => self.attach(&name, &data, window, cx),
                Err(error) => self.state = State::Failed(format!("{name}: {error}")),
            }
            found = true;
        }
        found
    }

    fn attach(&mut self, name: &str, data: &[u8], window: &mut Window, cx: &mut Context<Self>) {
        match self.desk.vault.sketch(&self.slug, name, data) {
            Ok(place) => {
                let link = format!("![{}]({place})\n", path::split(name).0);
                self.body.update(cx, |body, cx| {
                    let before = body.value();
                    let before = before.get(..body.cursor()).unwrap_or_default();
                    let lead = if before.is_empty() || before.ends_with('\n') {
                        ""
                    } else {
                        "\n\n"
                    };
                    body.insert(format!("{lead}{link}"), window, cx);
                });
            }
            Err(error) => self.state = State::Failed(error.to_string()),
        }
        cx.notify();
    }

    fn note(&self) -> Div {
        match &self.state {
            State::Saved => parts::faint("Salvo"),
            State::Typing => parts::faint("Salvando…"),
            State::Clash(_) => div(),
            State::Failed(why) => {
                parts::faint(format!("Não salvou: {why}")).text_color(rgb(theme::ACCENT))
            }
        }
    }

    fn clash(&self, cx: &mut Context<Self>) -> Option<Div> {
        let State::Clash(disk) = &self.state else {
            return None;
        };
        let disk = disk.clone();
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .rounded(px(10.))
                .bg(rgb(theme::ACCENT_SOFT))
                .child("Este tópico mudou no arquivo enquanto você escrevia, talvez por um agente. O seu texto ainda não foi salvo.")
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("mine")
                                .primary()
                                .small()
                                .label("Ficar com o meu")
                                .on_click(cx.listener(|editor, _, _, cx| editor.keep(cx))),
                        )
                        .child(Button::new("theirs").small().label("Usar o do arquivo").on_click(
                            cx.listener(move |editor, _, window, cx| {
                                editor.take(disk.clone(), window, cx);
                            }),
                        )),
                ),
        )
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.save();
        if let State::Clash(_) = self.state {
            let name = format!("{} (não salvo)", self.title);
            let _ = self.desk.vault.write_topic(&self.slug, &name, &self.typed);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Weigh {
    Same,
    Write,
    Clash,
}

fn weigh(base: &str, disk: &str, typed: &str) -> Weigh {
    if typed == disk {
        Weigh::Same
    } else if disk == base {
        Weigh::Write
    } else {
        Weigh::Clash
    }
}

impl Render for Editor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let editor = cx.entity();
        let text = Textarea::new(&self.body)
            .appearance(false)
            .text_size(theme::size(15.))
            .line_height(relative(1.6))
            .on_paste(move |clip, window, cx| {
                editor.update(cx, |editor, cx| editor.pasted(clip, window, cx))
            });
        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(|editor, _: &Finish, _, cx| editor.finish(cx)))
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(theme::OUTLINE))
            .drag_over::<ExternalPaths>(|style, _, _, _| style.border_color(rgb(theme::ACCENT)))
            .on_drop(cx.listener(|editor, paths: &ExternalPaths, window, cx| {
                editor.dropped(paths.paths(), window, cx);
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        Input::new(&self.name)
                            .appearance(false)
                            .flex_1()
                            .h(theme::size(44.))
                            .line_height(theme::size(34.))
                            .text_size(theme::size(24.))
                            .font_bold(),
                    )
                    .child(self.note().flex_none())
                    .child(
                        Button::new("done")
                            .small()
                            .icon(Glyph::Check)
                            .label("Pronto")
                            .tooltip("Esc")
                            .on_click(cx.listener(|editor, _, _, cx| editor.finish(cx))),
                    ),
            )
            .children(self.clash(cx))
            .child(text)
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn two_hands_on_a_topic_do_not_erase_each_other() {
        assert_eq!(weigh("a", "a", "ab"), Weigh::Write);
        assert_eq!(weigh("a", "agente", "ab"), Weigh::Clash);
        assert_eq!(weigh("a", "ab", "ab"), Weigh::Same);
    }
}
