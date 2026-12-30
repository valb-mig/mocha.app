use gpui_kit::component::StyledExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::text::fold;

use super::glyph::Glyph;
use super::place::{Leaf, Place};
use super::theme;

const WIDTH: Pixels = px(620.);
const TALL: Pixels = px(520.);
const EACH: usize = 7;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Do {
    Go(Place),
    Version(u32),
    Phone,
    Tablet,
    Desktop,
    Browser,
    Review,
    Folder,
    Create(String),
    Copy(String),
}

#[derive(Clone, Debug)]
pub struct Pick {
    pub section: &'static str,
    pub glyph: Glyph,
    pub label: String,
    pub note: String,
    pub run: Do,
    pub far: bool,
}

impl Pick {
    pub fn new(section: &'static str, glyph: Glyph, label: impl Into<String>, run: Do) -> Self {
        Self {
            section,
            glyph,
            label: label.into(),
            note: String::new(),
            run,
            far: false,
        }
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn far(mut self) -> Self {
        self.far = true;
        self
    }
}

pub enum Chosen {
    Run(Do),
    Closed,
}

impl EventEmitter<Chosen> for Palette {}

pub struct Palette {
    scope: Option<String>,
    picks: Vec<Pick>,
    input: Entity<InputState>,
    at: usize,
    list: ScrollHandle,
    _typing: Subscription,
}

actions!(palette, [Next, Previous, Leave]);

pub const CONTEXT: &str = "Palette";

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", Next, Some(CONTEXT)),
        KeyBinding::new("up", Previous, Some(CONTEXT)),
        KeyBinding::new("escape", Leave, Some(CONTEXT)),
    ]);
}

impl Palette {
    pub fn new(
        scope: Option<String>,
        picks: Vec<Pick>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = match scope {
            Some(_) => "Buscar aqui, ou apague de novo para buscar em tudo",
            None => "Buscar ideia, projeto ou ação",
        };
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        input.update(cx, |input, cx| input.focus(window, cx));
        let typing = cx.subscribe(&input, |palette, _, event, cx| match event {
            InputEvent::Change => {
                palette.at = 0;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => palette.choose(palette.at, cx),
            _ => {}
        });
        Self {
            scope,
            picks,
            input,
            at: 0,
            list: ScrollHandle::new(),
            _typing: typing,
        }
    }

    fn found(&self, cx: &App) -> Vec<Pick> {
        let typed = self.input.read(cx).value().to_string();
        filter(&self.picks, &typed, self.scope.is_some())
    }

    fn choose(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(pick) = self.found(cx).get(at) {
            cx.emit(Chosen::Run(pick.run.clone()));
        }
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let count = self.found(cx).len();
        if count > 0 {
            self.at = (self.at + count).saturating_add_signed(by) % count;
            self.list.scroll_to_item(self.at);
            cx.notify();
        }
    }

    fn widen(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let empty = self.input.read(cx).value().is_empty();
        if event.keystroke.key == "backspace" && empty && self.scope.take().is_some() {
            self.at = 0;
            cx.notify();
        }
    }
}

pub fn filter(picks: &[Pick], typed: &str, scoped: bool) -> Vec<Pick> {
    let wanted = fold(typed);
    let words: Vec<&str> = wanted.split_whitespace().collect();
    let mut found: Vec<Pick> = Vec::new();
    for pick in picks {
        let text = fold(&format!("{} {}", pick.label, pick.note));
        let fits = words.iter().all(|word| text.contains(word));
        let near = !pick.far || !scoped;
        let room = found
            .iter()
            .filter(|one| one.section == pick.section)
            .count()
            < EACH;
        if fits && near && (room || !wanted.is_empty()) {
            found.push(pick.clone());
        }
    }
    if !scoped && !wanted.is_empty() {
        let name = typed.trim().to_owned();
        let label = format!("Criar a ideia \"{name}\"");
        found.push(Pick::new("Fazer", Glyph::Plus, label, Do::Create(name)));
    }
    found
}

pub fn leaves(slug: &str, section: &'static str) -> Vec<Pick> {
    let pick = |glyph, leaf: Leaf| {
        Pick::new(
            section,
            glyph,
            leaf.name(),
            Do::Go(Place::Leaf(slug.to_owned(), leaf)),
        )
    };
    vec![
        pick(Glyph::Text, Leaf::Briefing),
        pick(Glyph::Images, Leaf::Board),
        pick(Glyph::System, Leaf::System),
        pick(Glyph::Notes, Leaf::Notes),
    ]
}

impl Render for Palette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let found = self.found(cx);
        let mut last = "";
        let mut lines = Vec::new();
        for (index, pick) in found.iter().enumerate() {
            let head = (pick.section != last).then_some(pick.section);
            last = pick.section;
            let here = index == self.at;
            lines.push(
                div()
                    .flex()
                    .flex_col()
                    .children(head.map(|head| {
                        div()
                            .px_2()
                            .pt_2()
                            .pb_1()
                            .text_size(theme::size(13.))
                            .font_medium()
                            .text_color(rgb(theme::FADED))
                            .child(head)
                    }))
                    .child(
                        div()
                            .id(index)
                            .flex()
                            .items_center()
                            .gap_3()
                            .h(theme::size(36.))
                            .px_2()
                            .rounded(px(6.))
                            .cursor_pointer()
                            .when(here, |this| this.bg(rgb(theme::HOVER)))
                            .hover(|style| style.bg(rgb(theme::HOVER)))
                            .child(
                                pick.glyph
                                    .icon(16., if here { theme::ACCENT } else { theme::FADED }),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .child(pick.label.clone()),
                            )
                            .child(super::parts::faint(pick.note.clone()))
                            .on_click(
                                cx.listener(move |palette, _, _, cx| palette.choose(index, cx)),
                            ),
                    ),
            );
        }
        let none = lines.is_empty();
        let field = div()
            .flex()
            .items_center()
            .gap_2()
            .h(theme::size(48.))
            .px_4()
            .border_b_1()
            .border_color(rgb(theme::LINE))
            .child(Glyph::Search.icon(16., theme::FADED))
            .children(self.scope.clone().map(|scope| {
                div()
                    .flex_none()
                    .px_2()
                    .py(px(2.))
                    .rounded(px(4.))
                    .bg(rgb(theme::ACCENT_SOFT))
                    .text_size(theme::size(13.))
                    .font_medium()
                    .text_color(rgb(theme::ACCENT))
                    .child(scope)
            }))
            .child(
                div()
                    .flex_1()
                    .child(Input::new(&self.input).appearance(false)),
            );
        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(|palette, _: &Next, _, cx| palette.step(1, cx)))
            .on_action(cx.listener(|palette, _: &Previous, _, cx| palette.step(-1, cx)))
            .on_action(cx.listener(|_, _: &Leave, _, cx| cx.emit(Chosen::Closed)))
            .capture_key_down(cx.listener(|palette, event, _, cx| palette.widen(event, cx)))
            .occlude()
            .w(WIDTH)
            .max_h(TALL)
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(theme::OUTLINE))
            .bg(rgb(theme::PAPER))
            .shadow_xl()
            .child(field)
            .child(
                div()
                    .id("found")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.list)
                    .p_2()
                    .children(lines)
                    .when(none, |this| {
                        this.child(
                            div()
                                .p_4()
                                .text_color(rgb(theme::FADED))
                                .child("Nada com esse nome aqui"),
                        )
                    }),
            )
            .on_mouse_down_out(cx.listener(|_, _, _, cx| cx.emit(Chosen::Closed)))
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    fn picks() -> Vec<Pick> {
        let go = |name: &str| Do::Go(Place::Idea(name.into()));
        vec![
            Pick::new("Nesta tela", Glyph::Phone, "Ver no celular", Do::Phone),
            Pick::new("Ideias", Glyph::Idea, "Aço personal", go("aco")).far(),
            Pick::new("Ideias", Glyph::Idea, "corvo", go("corvo"))
                .note("v7")
                .far(),
        ]
    }

    fn labels(typed: &str, scoped: bool) -> Vec<String> {
        filter(&picks(), typed, scoped)
            .into_iter()
            .map(|pick| pick.label)
            .collect()
    }

    #[test]
    fn a_scope_hides_what_is_far() {
        assert_eq!(labels("", true), ["Ver no celular"]);
        assert_eq!(labels("corvo", true), Vec::<String>::new());
        assert_eq!(labels("", false).len(), 3);
    }

    #[test]
    fn accents_do_not_matter_and_a_new_idea_is_offered() {
        assert_eq!(
            labels("aco pers", false),
            ["Aço personal", "Criar a ideia \"aco pers\""]
        );
        assert_eq!(labels("V7", false)[0], "corvo");
    }
}
