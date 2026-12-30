use std::path::{Path, PathBuf};

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::text::TextView;
use gpui_kit::prelude::*;
use gpui_kit::*;

use mocha_core::path;
use percent_encoding::percent_decode_str;

use super::data::Open;
use super::parts;
use super::place::Leaf;
use super::room::Room;
use super::theme;

const TEXT: Pixels = px(760.);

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
            Leaf::Briefing => self.briefing(&open, cx),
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
                    .track_scroll(&self.page)
                    .p_8()
                    .when(leaf == Leaf::Board, |this| {
                        this.drag_over::<ExternalPaths>(|style, _, _, _| {
                            style.bg(rgb(theme::HOVER))
                        })
                        .on_drop(cx.listener(
                            |room, paths: &ExternalPaths, _, cx| {
                                room.dropped(paths, cx);
                            },
                        ))
                    })
                    .child(page),
            )
            .into_any_element()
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

pub fn prose(id: SharedString, body: &str, place: &Path) -> Div {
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
