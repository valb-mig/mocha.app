use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::blend::color::{self, Paint};
use mocha_infra::cover::Job;

use super::covers::{Gallery, Look};
use super::glyph::Glyph;
use super::theme;

pub fn title(text: impl Into<SharedString>, note: Option<String>) -> Div {
    div()
        .flex()
        .items_baseline()
        .gap_2()
        .child(
            div()
                .text_size(theme::size(15.))
                .font_semibold()
                .child(text.into()),
        )
        .children(note.map(faint))
}

pub fn faint(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme::size(13.))
        .text_color(rgb(theme::FADED))
        .child(text.into())
}

pub fn row(
    id: impl Into<ElementId>,
    glyph: Glyph,
    name: impl Into<SharedString>,
    here: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h(theme::size(32.))
        .px_2()
        .rounded(px(6.))
        .cursor_pointer()
        .text_size(theme::size(14.))
        .text_color(rgb(if here { theme::INK } else { theme::GRAPHITE }))
        .when(here, |this| this.bg(rgb(theme::HOVER)).font_semibold())
        .hover(|style| style.bg(rgb(theme::HOVER)))
        .child(glyph.icon(16., if here { theme::ACCENT } else { theme::FADED }))
        .child(div().flex_1().min_w_0().truncate().child(name.into()))
}

pub fn count(number: usize) -> Div {
    div()
        .flex_none()
        .text_size(theme::size(12.))
        .font_normal()
        .text_color(rgb(theme::FADED))
        .child(number.to_string())
}

pub fn picture(
    job: Option<&Job>,
    name: &str,
    gallery: &Entity<Gallery>,
    cx: &mut App,
) -> AnyElement {
    let look = job.map(|job| gallery.update(cx, |gallery, cx| gallery.look(job, cx)));
    match look {
        Some(Look::Ready(cover)) => img(cover.path)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element(),
        Some(Look::Soon) => div().size_full().bg(rgb(theme::HOVER)).into_any_element(),
        Some(Look::Never) | None => {
            let letter = name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_size(theme::size(40.))
                .font_bold()
                .text_color(rgb(theme::LINE))
                .child(letter)
                .into_any_element()
        }
    }
}

pub fn ago(iso: &str) -> String {
    let now = mocha_core::time::now();
    let Some(then) = mocha_core::time::parse(iso) else {
        return String::new();
    };
    let minutes = ((now - then) / 60_000.).max(0.) as u64;
    let told = |number: u64, one: &str, many: &str| {
        format!("há {number} {}", if number == 1 { one } else { many })
    };
    match minutes {
        0 => "agora".into(),
        1..60 => told(minutes, "minuto", "minutos"),
        60..1440 => told(minutes / 60, "hora", "horas"),
        1440..43_200 => told(minutes / 1440, "dia", "dias"),
        43_200..525_600 => told(minutes / 43_200, "mês", "meses"),
        _ => told(minutes / 525_600, "ano", "anos"),
    }
}

pub fn paint(value: &str) -> Option<Rgba> {
    let Paint {
        red,
        green,
        blue,
        alpha,
    } = color::parse(value)?;
    Some(Rgba {
        r: red,
        g: green,
        b: blue,
        a: alpha,
    })
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn time_is_told_in_words() {
        let back = |minutes: f64| {
            ago(&mocha_core::time::iso(
                mocha_core::time::now() - minutes * 60_000. - 500.,
            ))
        };
        assert_eq!(back(0.), "agora");
        assert_eq!(back(1.), "há 1 minuto");
        assert_eq!(back(150.), "há 2 horas");
        assert_eq!(back(1440. * 6.), "há 6 dias");
        assert_eq!(ago("?"), "");
    }
}
