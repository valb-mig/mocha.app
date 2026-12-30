use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, StyledExt as _, TitleBar};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::blend::device::Device;
use mocha_core::idea::Kind;

use super::glyph::Glyph;
use super::place::{Place, Step};
use super::room::{NARROW, Room};
use super::{controls, parts, theme};

const TALL: Pixels = px(52.);
const SEARCH: Pixels = px(420.);

pub fn bar(room: &Room, window: &mut Window, cx: &mut Context<Room>) -> impl IntoElement + use<> {
    let inner = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_4()
        .pr_3()
        .child(trail(room, cx))
        .child(search(room, window.viewport_size().width >= NARROW, cx))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .justify_end()
                .items_center()
                .gap_1()
                .children(actions(room, cx)),
        );
    div()
        .flex()
        .flex_none()
        .bg(rgb(theme::DESK))
        .border_b_1()
        .border_color(rgb(theme::LINE))
        .child(
            div().flex_1().min_w_0().child(
                TitleBar::new()
                    .h(TALL)
                    .window_controls(!cfg!(windows))
                    .child(inner),
            ),
        )
        .when(cfg!(windows), |this| {
            this.child(controls::controls(TALL, window))
        })
}

fn trail(room: &Room, cx: &mut Context<Room>) -> Div {
    let steps = room.trail();
    let last = steps.len() - 1;
    let mut parts = Vec::new();
    for (index, Step { label, to }) in steps.into_iter().enumerate() {
        if index > 0 {
            parts.push(
                div()
                    .flex_none()
                    .text_color(rgb(theme::OUTLINE))
                    .child("/")
                    .into_any_element(),
            );
        }
        let color = if index == last {
            theme::INK
        } else {
            theme::GRAPHITE
        };
        let step = div()
            .id(("step", index))
            .flex_shrink(1.)
            .min_w_0()
            .truncate()
            .px_2()
            .py_1()
            .rounded(px(6.))
            .cursor_pointer()
            .text_color(rgb(color))
            .when(index == 0, |this| {
                this.flex_none().font_bold().text_size(theme::size(15.))
            })
            .when(index == last && index > 0, |this| this.font_semibold())
            .hover(|style| style.bg(rgb(theme::HOVER)))
            .child(label)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |room, _, _, cx| room.go(to.clone(), cx)));
        parts.push(step.into_any_element());
    }
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .text_size(theme::size(14.))
        .children(parts)
}

fn search(room: &Room, wide: bool, cx: &mut Context<Room>) -> impl IntoElement + use<> {
    let hint = match &room.place {
        Place::Home => "Buscar ideia, projeto ou ação",
        Place::Screen(..) => "Buscar nesta tela",
        Place::Idea(_) | Place::Leaf(..) => "Buscar nesta ideia",
    };
    div()
        .id("search")
        .flex()
        .flex_shrink(1.)
        .items_center()
        .gap_2()
        .when(wide, |this| this.w(SEARCH))
        .when(!wide, |this| this.flex_none())
        .h(theme::size(34.))
        .px_3()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(theme::LINE))
        .bg(rgb(theme::PAPER))
        .cursor_text()
        .text_color(rgb(theme::FADED))
        .hover(|style| style.border_color(rgb(theme::OUTLINE)))
        .child(Glyph::Search.icon(16., theme::FADED))
        .when(wide, |this| {
            this.child(div().flex_1().min_w_0().truncate().child(hint))
        })
        .child(
            div()
                .flex_none()
                .font(theme::font(theme::CODE, FontWeight::NORMAL))
                .text_size(theme::size(11.))
                .child("Ctrl K"),
        )
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(|room, _, window, cx| room.search(window, cx)))
}

fn actions(room: &Room, cx: &mut Context<Room>) -> Vec<AnyElement> {
    match &room.place {
        Place::Home => vec![
            Button::new("new")
                .primary()
                .icon(Glyph::Plus)
                .label("Nova ideia")
                .tooltip("Escreva o nome na busca e aperte Enter")
                .on_click(cx.listener(|room, _, window, cx| room.search(window, cx)))
                .into_any_element(),
        ],
        Place::Screen(..) => {
            let piece = room
                .open
                .as_ref()
                .is_some_and(|open| open.idea.kind == Kind::Piece);
            let mut all = Vec::new();
            if !piece {
                all.push(devices(room, cx).into_any_element());
            }
            all.push(
                Button::new("browser")
                    .ghost()
                    .small()
                    .icon(Glyph::External)
                    .tooltip("Abrir no navegador (Ctrl O)")
                    .on_click(cx.listener(|room, _, _, cx| room.browse(cx)))
                    .into_any_element(),
            );
            let waiting = room.open.as_ref().map_or(0, |open| open.waiting().count());
            let label = if waiting > 0 {
                format!("Revisar  {waiting}")
            } else {
                "Revisar".into()
            };
            all.push(
                Button::new("review")
                    .map(|button| {
                        if room.reviewing {
                            button.primary()
                        } else {
                            button.ghost()
                        }
                    })
                    .small()
                    .icon(Glyph::Review)
                    .label(label)
                    .tooltip("Marcar áreas da tela e comentar (Ctrl R)")
                    .on_click(cx.listener(|room, _, _, cx| room.review(!room.reviewing, cx)))
                    .into_any_element(),
            );
            all
        }
        Place::Idea(_) | Place::Leaf(..) => {
            let edited = room
                .open
                .as_ref()
                .map(|open| parts::ago(&open.idea.updated));
            edited
                .into_iter()
                .map(|told| parts::faint(told).into_any_element())
                .collect()
        }
    }
}

fn devices(room: &Room, cx: &mut Context<Room>) -> Div {
    let all = [
        (Device::Desktop, Glyph::Desktop, "Computador"),
        (Device::Tablet, Glyph::Tablet, "Tablet"),
        (Device::Mobile, Glyph::Phone, "Celular"),
    ];
    let one = |(device, glyph, name): (Device, Glyph, &'static str)| {
        let here = room.device == device;
        div()
            .id(name)
            .role(Role::Button)
            .aria_label(name)
            .flex()
            .items_center()
            .justify_center()
            .w(px(34.))
            .h(px(28.))
            .rounded(px(4.))
            .cursor_pointer()
            .when(here, |this| this.bg(rgb(theme::HOVER)))
            .child(glyph.icon(16., if here { theme::ACCENT } else { theme::FADED }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |room, _, _, cx| room.turn(device, cx)))
    };
    let all = all.map(one);
    div()
        .flex()
        .flex_none()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(6.))
        .bg(rgb(theme::PAPER))
        .children(all)
}
