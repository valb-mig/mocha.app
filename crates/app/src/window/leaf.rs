use std::path::{Path, PathBuf};

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::text::TextView;
use gpui_kit::prelude::*;
use gpui_kit::*;

use mocha_core::path;
use percent_encoding::percent_decode_str;

use super::data::{self, Open};
use super::parts;
use super::place::Leaf;
use super::room::Room;
use super::theme;

const TEXT: Pixels = px(760.);
const PHOTO: f32 = 260.;

impl Room {
    pub fn leaf_page(
        &mut self,
        leaf: Leaf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(open) = self.open.clone() else {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(Spinner::new())
                .into_any_element();
        };
        let page = match leaf {
            Leaf::Briefing => self.briefing(&open),
            Leaf::Notes => self.notes(&open),
            Leaf::System => system(&open),
            Leaf::Board => self.photos(&open, window, cx),
        };
        div()
            .flex()
            .size_full()
            .when(self.sidebar, |this| this.child(self.side(&open, cx)))
            .child(
                div()
                    .image_cache(retain_all((leaf.name(), 0usize)))
                    .id(leaf.name())
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .p_8()
                    .child(page),
            )
            .into_any_element()
    }

    fn photos(&mut self, open: &Open, window: &mut Window, cx: &mut Context<Self>) -> Div {
        if open.board.is_empty() {
            return none("Nenhuma referência ainda. Peça ao agente para juntar algumas.");
        }
        let room = f32::from(window.viewport_size().width) - 340.;
        let columns = ((room / PHOTO) as usize).clamp(1, 6);
        let mut stacks: Vec<Vec<AnyElement>> = (0..columns).map(|_| Vec::new()).collect();
        for (index, reference) in open.board.iter().enumerate() {
            let job = data::photo(&self.desk, reference);
            let file = self.desk.disk.place(&reference.path);
            let look = self
                .gallery
                .update(cx, |gallery, cx| gallery.look(&job, cx));
            let picture = match look {
                super::covers::Look::Ready(cover) => div()
                    .w_full()
                    .aspect_ratio(cover.ratio)
                    .child(img(cover.path).size_full())
                    .into_any_element(),

                _ => div()
                    .w_full()
                    .h(px(160.))
                    .bg(rgb(theme::HOVER))
                    .into_any_element(),
            };
            let about = [Some(reference.folder.clone()), reference.note.clone()];
            let about: Vec<String> = about
                .into_iter()
                .flatten()
                .filter(|text| !text.is_empty())
                .collect();
            stacks[index % columns].push(
                div()
                    .id(("photo", index))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .cursor_pointer()
                    .child(div().overflow_hidden().rounded(px(10.)).child(picture))
                    .when(!about.is_empty(), |this| {
                        this.child(parts::faint(about.join(": ")))
                    })
                    .on_click(move |_, _, cx| cx.open_with_system(&file))
                    .into_any_element(),
            );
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
        div().flex().items_start().gap_4().children(stacks)
    }

    fn briefing(&self, open: &Open) -> Div {
        let place = self.desk.disk.place(&path::briefing(&open.idea.slug));
        let written: Vec<_> = open
            .briefing
            .iter()
            .filter(|(_, body)| !body.trim().is_empty())
            .collect();
        if written.is_empty() {
            return none("O briefing está vazio.");
        }
        div()
            .max_w(TEXT)
            .flex()
            .flex_col()
            .gap_8()
            .children(written.into_iter().map(|(title, body)| {
                let id = SharedString::from(format!("topic {title}"));
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_size(theme::size(24.))
                            .font_bold()
                            .child(title.clone()),
                    )
                    .child(prose(id, body, &place))
            }))
    }

    fn notes(&self, open: &Open) -> Div {
        let place = open
            .blend
            .as_ref()
            .map(|blend| self.desk.disk.place(&blend.path))
            .unwrap_or_default();
        if open.notes.trim().is_empty() {
            return none("Esta versão não tem notas.");
        }
        div()
            .max_w(TEXT)
            .child(prose("notes".into(), &open.notes, &place))
    }
}

fn system(open: &Open) -> Div {
    let colors = open.colors.iter().map(|(name, value)| {
        let color = parts::paint(value);
        div()
            .flex()
            .flex_col()
            .gap_1()
            .w(px(120.))
            .child(
                div()
                    .h(px(64.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(rgb(theme::LINE))
                    .when_some(color, |this, color| this.bg(color)),
            )
            .child(div().truncate().font_medium().child(name.clone()))
            .child(parts::faint(value.clone()))
    });
    let components = open.components.iter().map(|(name, about)| {
        div()
            .flex()
            .gap_4()
            .py_3()
            .border_t_1()
            .border_color(rgb(theme::LINE))
            .child(
                div()
                    .flex_none()
                    .w(px(200.))
                    .font_medium()
                    .child(name.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(rgb(theme::GRAPHITE))
                    .child(about.clone()),
            )
    });
    if open.colors.is_empty() && open.components.is_empty() {
        return none("Esta versão não tem cores nem componentes separados.");
    }
    div()
        .max_w(px(900.))
        .flex()
        .flex_col()
        .gap_8()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(parts::title("Cores", None))
                .child(div().flex().flex_wrap().gap_4().children(colors)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(div().pb_3().child(parts::title("Componentes", None)))
                .children(components),
        )
}

fn prose(id: SharedString, body: &str, place: &Path) -> Div {
    let place = place.to_owned();
    let shown = TextView::markdown(id, body.to_owned())
        .selectable(true)
        .image_source(move |link| {
            let inner = percent_decode_str(link).decode_utf8_lossy();
            match path::within("", &inner) {
                Ok(inner) => place.join(inner).into(),
                Err(_) => PathBuf::new().into(),
            }
        });
    div()
        .text_size(theme::size(15.))
        .line_height(relative(1.6))
        .text_color(rgb(theme::GRAPHITE))
        .child(shown)
}

fn none(text: &'static str) -> Div {
    div().text_color(rgb(theme::FADED)).child(text)
}
