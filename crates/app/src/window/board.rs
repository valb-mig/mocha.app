use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::board::{Note, Reference};
use mocha_core::web::Image;
use mocha_core::{Error, Result, path};

use super::covers::Look;
use super::data::{self, Open};
use super::glyph::Glyph;
use super::place::{Leaf, Place};
use super::room::Room;
use super::viewer::{Seen, Viewer};
use super::{parts, theme};

const PHOTO: f32 = 260.;

#[derive(Clone)]
struct Carried {
    id: String,
    name: String,
}

impl Render for Carried {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded(px(6.))
            .bg(rgb(theme::FILL))
            .text_color(rgb(theme::ON_FILL))
            .text_size(theme::size(13.))
            .child(self.name.clone())
    }
}

pub enum Naming {
    New,
    Old(String),
}

impl Room {
    pub fn photos(&mut self, open: &Open, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let shown: Vec<&Reference> = self.chosen_board(open);
        let room = f32::from(window.viewport_size().width) - 340.;
        let columns = ((room / PHOTO) as usize).clamp(1, 6);
        let mut stacks: Vec<Vec<AnyElement>> = (0..columns).map(|_| Vec::new()).collect();
        let mut heights = vec![0f32; columns];
        for (index, reference) in shown.iter().enumerate() {
            let job = data::photo(&self.desk, reference);
            let look = self
                .gallery
                .update(cx, |gallery, cx| gallery.look(&job, cx));
            let ratio = if let Look::Ready(cover) = &look {
                cover.ratio
            } else {
                1.4
            };
            let shortest = heights.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1));
            let at = shortest.map_or(0, |(at, _)| at);
            heights[at] += 1. / ratio.max(0.1) + if reference.note.is_some() { 0.25 } else { 0.08 };
            stacks[at].push(self.photo(index, reference, look, cx));
        }
        let stacks = stacks.into_iter().map(|stack| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_5()
                .children(stack)
        });
        let empty = shown.is_empty();
        let hint = if open.board.is_empty() {
            "Cole ou solte aqui imagens e links do que você gosta: um app, um site, um pin. O agente olha tudo antes de desenhar."
        } else {
            "Nada aqui ainda. Cole, solte ou arraste imagens para esta pasta."
        };
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(self.shelf(open, cx))
            .when(empty, |this| {
                this.child(
                    div()
                        .max_w(px(520.))
                        .line_height(relative(1.55))
                        .text_color(rgb(theme::FADED))
                        .child(hint),
                )
            })
            .child(div().flex().items_start().gap_4().children(stacks))
    }

    fn chosen_board<'o>(&self, open: &'o Open) -> Vec<&'o Reference> {
        let inside = |one: &&Reference| {
            self.folder
                .as_ref()
                .is_none_or(|folder| one.folder == *folder)
        };
        open.board.iter().filter(inside).collect()
    }

    fn shelf(&self, open: &Open, cx: &mut Context<Self>) -> Div {
        let count = |folder: &str| open.board.iter().filter(|one| one.folder == folder).count();
        let mut chips = vec![self.chip("Todas", None, open.board.len(), cx)];
        if !open.folders.is_empty() {
            chips.push(self.chip("Fora de pasta", Some(String::new()), count(""), cx));
        }
        for name in &open.folders {
            chips.push(self.chip(name, Some(name.clone()), count(name), cx));
        }
        let naming = self.naming.as_ref().map(|(_, input, _)| {
            div()
                .w(px(200.))
                .child(Input::new(input).small())
                .into_any_element()
        });
        let named = self.folder.clone().filter(|folder| !folder.is_empty());
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .children(chips)
            .children(naming)
            .when(self.naming.is_none(), |this| {
                this.child(
                    Button::new("folder")
                        .ghost()
                        .small()
                        .icon(Glyph::Newfolder)
                        .label("Nova pasta")
                        .tooltip("Uma pasta por assunto: o agente pode olhar só ela")
                        .on_click(cx.listener(|room, _, window, cx| {
                            room.name_folder(Naming::New, window, cx)
                        })),
                )
                .children(named.map(|name| {
                    let gone = name.clone();
                    div()
                        .flex()
                        .child(
                            Button::new("rename")
                                .ghost()
                                .small()
                                .icon(Glyph::Edit)
                                .tooltip("Renomear a pasta")
                                .on_click(cx.listener(move |room, _, window, cx| {
                                    room.name_folder(Naming::Old(name.clone()), window, cx);
                                })),
                        )
                        .child(
                            Button::new("drop-folder")
                                .ghost()
                                .small()
                                .icon(Glyph::Trash)
                                .tooltip("Mandar a pasta, com as imagens, para a lixeira do vault")
                                .on_click(cx.listener(move |room, _, _, cx| {
                                    let slug = room.slug();
                                    let done = room.desk.vault.trash_folder(&slug, &gone);
                                    room.folder = None;
                                    room.settle(done, cx);
                                })),
                        )
                }))
            })
    }

    fn chip(
        &self,
        label: &str,
        folder: Option<String>,
        count: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let here = self.folder == folder;
        let (target, dropped) = (folder.clone(), folder.clone());
        div()
            .id(SharedString::from(format!("chip {label}")))
            .flex()
            .items_center()
            .gap_2()
            .h(theme::size(32.))
            .px_3()
            .rounded(px(6.))
            .cursor_pointer()
            .bg(rgb(if here { theme::HOVER } else { theme::PAPER }))
            .border_1()
            .border_color(rgb(if here { theme::OUTLINE } else { theme::LINE }))
            .when(here, |this| this.font_semibold())
            .hover(|style| style.border_color(rgb(theme::OUTLINE)))
            .child(label.to_owned())
            .child(parts::count(count))
            .when(folder.is_some(), |this| {
                this.drag_over::<Carried>(|style, _, _, _| {
                    style
                        .border_color(rgb(theme::ACCENT))
                        .bg(rgb(theme::ACCENT_SOFT))
                })
                .on_drop(cx.listener(move |room, carried: &Carried, _, cx| {
                    let to = dropped.clone().unwrap_or_default();
                    let moved = room
                        .desk
                        .vault
                        .move_reference(&room.slug(), &carried.id, &to);
                    room.settle(moved.map(drop), cx);
                }))
            })
            .on_click(cx.listener(move |room, _, _, cx| {
                room.folder = target.clone();
                cx.notify();
            }))
            .into_any_element()
    }

    fn photo(
        &self,
        index: usize,
        reference: &Reference,
        look: Look,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let picture = match look {
            Look::Ready(cover) => div()
                .w_full()
                .aspect_ratio(cover.ratio)
                .child(img(cover.path).size_full())
                .into_any_element(),
            Look::Soon => div()
                .w_full()
                .h(px(160.))
                .bg(rgb(theme::HOVER))
                .into_any_element(),
            Look::Never => div()
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(120.))
                .bg(rgb(theme::HOVER))
                .text_color(rgb(theme::FADED))
                .child("Não consegui abrir esta imagem")
                .into_any_element(),
        };
        let folder =
            Some(&reference.folder).filter(|name| self.folder.is_none() && !name.is_empty());
        let carried = Carried {
            id: reference.id.clone(),
            name: reference.file.clone(),
        };
        let id = reference.id.clone();
        div()
            .id(("photo", index))
            .flex()
            .flex_col()
            .gap_2()
            .cursor_pointer()
            .child(div().overflow_hidden().rounded(px(10.)).child(picture))
            .children(reference.note.clone().map(|note| {
                div()
                    .text_size(theme::size(13.))
                    .line_height(relative(1.45))
                    .text_color(rgb(theme::GRAPHITE))
                    .child(note)
            }))
            .children(folder.map(|name| parts::faint(name.clone())))
            .on_drag(carried, |carried, _, _, cx| {
                cx.stop_propagation();
                cx.new(|_| carried.clone())
            })
            .on_click(cx.listener(move |room, _, window, cx| room.view(&id, window, cx)))
            .into_any_element()
    }

    pub fn slug(&self) -> String {
        self.place.slug().unwrap_or_default().to_owned()
    }

    fn name_folder(&mut self, naming: Naming, window: &mut Window, cx: &mut Context<Self>) {
        let now = if let Naming::Old(name) = &naming {
            name.clone()
        } else {
            String::new()
        };
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Nome da pasta")
                .default_value(now)
        });
        input.update(cx, |input, cx| input.focus(window, cx));
        let heard = cx.subscribe_in(&input, window, |room, input, event, window, cx| {
            match event {
                InputEvent::PressEnter { .. } => {
                    let name = input.read(cx).value().trim().to_owned();
                    room.named(&name, cx);
                }
                InputEvent::Blur => room.naming = None,
                _ => return,
            }
            room.refocus(window, cx);
            cx.notify();
        });
        self.naming = Some((naming, input, heard));
        cx.notify();
    }

    fn named(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some((naming, ..)) = self.naming.take() else {
            return;
        };
        if name.is_empty() {
            return;
        }
        let (slug, vault) = (self.slug(), &self.desk.vault);
        let done = match naming {
            Naming::New => vault.new_folder(&slug, name),
            Naming::Old(old) => vault.rename_folder(&slug, &old, name),
        };
        if let Ok(name) = &done {
            self.folder = Some(name.clone());
        }
        self.settle(done.map(drop), cx);
    }

    fn view(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.open.clone() else {
            return;
        };
        let Some(reference) = open.board.iter().find(|one| one.id == id).cloned() else {
            return;
        };
        self.viewer = None;
        let (desk, slug, folders) = (self.desk.clone(), self.slug(), open.folders.clone());
        let viewer = cx.new(|cx| Viewer::new(desk, slug, reference, folders, window, cx));
        let heard = cx.subscribe_in(&viewer, window, Self::seen);
        self.viewer = Some((viewer, heard));
        cx.notify();
    }

    fn seen(
        &mut self,
        viewer: &Entity<Viewer>,
        seen: &Seen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = viewer.read(cx).reference.id.clone();
        match seen {
            Seen::Shut => {
                self.viewer = None;
                self.refocus(window, cx);
                self.enter(cx);
            }
            Seen::Step(by) => {
                let Some(open) = self.open.clone() else {
                    return;
                };
                let all = self.chosen_board(&open);
                let Some(at) = all.iter().position(|one| one.id == id) else {
                    return;
                };
                let next = (at + all.len()).saturating_add_signed(*by) % all.len();
                let next = all[next].id.clone();
                self.view(&next, window, cx);
            }
            Seen::Move(folder) => {
                self.viewer = None;
                let moved = self.desk.vault.move_reference(&self.slug(), &id, folder);
                self.settle(moved.map(drop), cx);
                self.refocus(window, cx);
            }
            Seen::Trash => {
                self.viewer = None;
                let done = self.desk.vault.trash_reference(&self.slug(), &id);
                self.settle(done, cx);
                self.refocus(window, cx);
            }
        }
        cx.notify();
    }

    pub fn paste(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.place, Place::Leaf(_, Leaf::Board)) {
            return;
        }
        let Some(clip) = cx.read_from_clipboard() else {
            return;
        };
        let mut given = Vec::new();
        for entry in clip.entries() {
            match entry {
                ClipboardEntry::Image(image) => given.push(Given::Image(
                    format!("colada.{}", image.format.extension()),
                    image.bytes.clone(),
                )),
                ClipboardEntry::ExternalPaths(paths) => {
                    given.extend(paths.paths().iter().cloned().map(Given::File));
                }
                ClipboardEntry::String(text) => given.extend(links(text.text())),
            }
        }
        self.gather(given, cx);
    }

    pub fn dropped(&mut self, paths: &ExternalPaths, cx: &mut Context<Self>) {
        self.gather(paths.paths().iter().cloned().map(Given::File).collect(), cx);
    }

    fn gather(&mut self, given: Vec<Given>, cx: &mut Context<Self>) {
        if given.is_empty() {
            self.notice = Some("Não achei imagem nem link para colar.".into());
            cx.notify();
            return;
        }
        let (desk, slug) = (self.desk.clone(), self.slug());
        let folder = self.folder.clone().unwrap_or_default();
        self.notice = Some("Juntando ao quadro…".into());
        cx.notify();
        let kept = cx.background_spawn(async move {
            let kept = given
                .into_iter()
                .map(|one| keep(&desk, &slug, &folder, one));
            kept.filter_map(Result::err)
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |room, cx| {
            let failed = kept.await;
            room.update(cx, |room, cx| {
                room.notice = (!failed.is_empty()).then(|| failed.join(". "));
                room.enter(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

enum Given {
    Image(String, Vec<u8>),
    File(PathBuf),
    Link(String),
}

fn links(text: &str) -> Vec<Given> {
    let words = text.split_whitespace();
    let urls = words.filter(|word| {
        ["http://", "https://", "data:image/"]
            .iter()
            .any(|start| word.starts_with(start))
    });
    urls.map(|url| Given::Link(url.to_owned())).collect()
}

fn keep(desk: &crate::desk::Desk, slug: &str, folder: &str, given: Given) -> Result<()> {
    let image = |name: String, data: Vec<u8>| {
        let image = Image {
            name,
            data,
            link: None,
        };
        desk.vault.add_image(slug, image, folder, None).map(drop)
    };
    match given {
        Given::Image(name, data) => image(name, data),
        Given::Link(url) => {
            let added = desk
                .vault
                .add_reference(slug, &*desk.net, &url, folder, Note::default());
            added.map(drop)
        }
        Given::File(file) => {
            let name = file
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            if !path::is_image(&name) {
                return Err(Error(format!("{name} não é imagem")));
            }
            let data = std::fs::read(&file).map_err(|error| Error(format!("{name}: {error}")))?;
            image(name, data)
        }
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn links_are_found_in_pasted_text() {
        let found = links("olha https://a.b/c.png e http://d.e\nftp://x nada");
        let urls: Vec<String> = found
            .into_iter()
            .filter_map(|one| {
                if let Given::Link(url) = one {
                    Some(url)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(urls, ["https://a.b/c.png", "http://d.e"]);
    }
}
