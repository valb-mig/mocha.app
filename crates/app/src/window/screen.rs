use gpui_kit::component::StyledExt as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::blend::{Blend, Screen, screen};

use super::data::Open;
use super::glyph::Glyph;
use super::parts;
use super::place::Place;
use super::room::Room;
use super::theme;

const SIDE: Pixels = px(256.);

impl Room {
    pub fn screen_page(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (Some(open), Some(stage)) = (self.open.clone(), self.stage.clone()) else {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(Spinner::new())
                .into_any_element();
        };
        div()
            .flex()
            .size_full()
            .when(self.sidebar, |this| this.child(self.side(&open, cx)))
            .child(div().flex_1().min_w_0().h_full().p_3().child(stage))
            .when(self.reviewing, |this| {
                this.child(self.comments_panel(&open, cx))
            })
            .into_any_element()
    }

    pub fn side(&self, open: &Open, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let blend = open.blend.as_ref();
        div()
            .id("side")
            .flex()
            .flex_col()
            .flex_none()
            .w(SIDE)
            .h_full()
            .overflow_y_scroll()
            .gap(px(2.))
            .p_3()
            .bg(rgb(theme::DESK))
            .border_r_1()
            .border_color(rgb(theme::LINE))
            .children(
                self.versions(open, cx)
                    .map(|versions| div().pb_3().child(versions)),
            )
            .child(self.links(open, cx))
            .child(heading("Telas"))
            .children(blend.map(|blend| self.tree(blend, open, cx)))
            .children(self.here(cx))
    }

    fn tree(&self, blend: &Blend, open: &Open, cx: &mut Context<Self>) -> Div {
        let mut all = div().flex().flex_col().gap(px(2.));
        for group in screen::groups(blend.live()) {
            if let [only] = group.screens[..] {
                all = all.child(self.leaf_row(only, open, cx));
                continue;
            }
            let name = group.name.to_owned();
            let here = group.screens.iter().any(|screen| self.at(screen));
            let folded = self.folded.contains(&name) != (blend.screens.len() > 24 && !here);
            let glyph = if folded { Glyph::Right } else { Glyph::Down };
            let id = SharedString::from(format!("group {name}"));
            let toggled = name.clone();
            all = all.child(
                parts::row(id, glyph, name, false)
                    .font_medium()
                    .text_color(rgb(theme::INK))
                    .child(parts::count(group.screens.len()))
                    .on_click(cx.listener(move |room, _, _, cx| {
                        if !room.folded.remove(&toggled) {
                            room.folded.insert(toggled.clone());
                        }
                        cx.notify();
                    })),
            );
            if !folded {
                let inside = group
                    .screens
                    .iter()
                    .map(|screen| self.leaf_row(screen, open, cx));
                let inside: Vec<_> = inside.collect();
                all = all.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .ml(px(15.))
                        .pl_2()
                        .border_l_1()
                        .border_color(rgb(theme::LINE))
                        .children(inside),
                );
            }
        }
        all
    }

    fn at(&self, screen: &Screen) -> bool {
        matches!(&self.place, Place::Screen(_, file) if *file == screen.file)
    }

    fn leaf_row(&self, screen: &Screen, open: &Open, cx: &mut Context<Self>) -> Stateful<Div> {
        let to = Place::Screen(open.idea.slug.clone(), screen.file.clone());
        let id = SharedString::from(screen.file.clone());
        parts::row(id, Glyph::Screen, screen.label.clone(), self.at(screen))
            .when(screen.fresh, |this| {
                this.child(
                    div()
                        .flex_none()
                        .size(px(7.))
                        .rounded_full()
                        .bg(rgb(theme::ACCENT)),
                )
            })
            .on_click(cx.listener(move |room, _, _, cx| room.go(to.clone(), cx)))
    }

    fn here(&self, cx: &mut Context<Self>) -> Option<Div> {
        let (_, screen) = self.shown()?;
        let (_, usage) = self
            .usage
            .as_ref()
            .filter(|(file, _)| *file == screen.file)?;
        let swatches = usage.colors.iter().filter_map(|(name, value)| {
            let color = parts::paint(value)?;
            let copied = format!("var({name})");
            let (label, told) = (
                name.trim_start_matches("--color-").to_owned(),
                value.clone(),
            );
            Some(
                div()
                    .id(SharedString::from(name.clone()))
                    .size(px(30.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(rgb(theme::LINE))
                    .bg(color)
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(theme::INK)))
                    .tooltip(move |window, cx| {
                        let text = format!("{label}, {told}. Clique para copiar");
                        gpui_kit::component::tooltip::Tooltip::new(text).build(window, cx)
                    })
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                    })),
            )
        });
        let swatches: Vec<_> = swatches.collect();
        let parts = usage.components.iter().map(|(name, times)| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .h(theme::size(26.))
                .px_2()
                .text_color(rgb(theme::GRAPHITE))
                .child(div().min_w_0().truncate().child(name.clone()))
                .child(parts::count(*times))
        });
        let parts: Vec<_> = parts.collect();
        Some(
            div()
                .flex()
                .flex_col()
                .child(heading("Nesta tela"))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .px_2()
                        .pb_3()
                        .children(swatches),
                )
                .children(parts),
        )
    }
}

fn heading(text: &'static str) -> Div {
    div()
        .px_2()
        .pt_5()
        .pb_1()
        .text_size(theme::size(13.))
        .font_medium()
        .text_color(rgb(theme::FADED))
        .child(text)
}
