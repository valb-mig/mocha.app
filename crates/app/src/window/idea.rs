use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::blend::comment::Comment;
use mocha_core::blend::{Status, screen};

use super::data::{self, Open};
use super::glyph::Glyph;
use super::parts;
use super::place::{Leaf, Place};
use super::room::{NARROW, Room};
use super::rows::{Row, Tile, lay};
use super::theme;

const PAGE: f32 = 1000.;
const SIDE: f32 = 320.;
const TILE: f32 = 230.;
const GAP: f32 = 16.;
const EXCERPT: usize = 420;

impl Room {
    pub fn idea_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = self.open.clone() else {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(Spinner::new())
                .into_any_element();
        };
        let wide = window.viewport_size().width >= NARROW;
        let side = if wide { SIDE } else { 0. };
        let width = (f32::from(window.viewport_size().width) - side).min(PAGE);
        let columns = (((width - 48. + GAP) / (TILE + GAP)) as usize).clamp(1, 4);
        self.arrange(columns, |room| room.screens(&open, columns));
        let main = if self.rows.is_empty() {
            let told = "Nenhuma tela ainda. Conte a ideia no briefing e peça o design a um agente.";
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .p_8()
                .text_color(rgb(theme::FADED))
                .child(told)
                .into_any_element()
        } else {
            self.scroller("idea", PAGE, cx)
        };
        div()
            .flex()
            .justify_center()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.heading(&open, cx))
                    .child(div().flex_1().min_h_0().child(main)),
            )
            .when(wide, |this| this.child(self.about(&open, cx)))
            .into_any_element()
    }

    fn heading(&self, open: &Open, cx: &mut Context<Self>) -> Div {
        div().flex().flex_none().justify_center().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .w_full()
                .max_w(px(PAGE))
                .px(px(24.))
                .pt(px(28.))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(theme::size(28.))
                        .font_bold()
                        .child(open.idea.name.clone()),
                )
                .children(self.versions(open, cx)),
        )
    }

    pub fn versions(
        &self,
        open: &Open,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let blend = open.blend.as_ref()?;
        let label = match &blend.title {
            Some(title) => format!("v{}  {title}", blend.version),
            None => format!("v{}", blend.version),
        };
        let (heads, room, now) = (open.heads.clone(), cx.entity(), blend.version);
        Some(
            div().flex_none().max_w(px(280.)).child(
                Button::new("versions")
                    .small()
                    .label(label)
                    .dropdown_caret(true)
                    .dropdown_menu(move |menu, _, _| {
                        let menu = menu.scrollable(true).max_h(px(420.)).min_w(px(260.));
                        heads.iter().fold(menu, |menu, (version, title)| {
                            let (version, room) = (*version, room.clone());
                            let title = title.clone().unwrap_or_default();
                            menu.item(
                                PopupMenuItem::new(format!("v{version}  {title}"))
                                    .checked(version == now)
                                    .on_click(move |_, _, cx| {
                                        room.update(cx, |room, cx| room.pick(version, cx));
                                    }),
                            )
                        })
                    }),
            ),
        )
    }

    fn screens(&self, open: &Open, columns: usize) -> Vec<Row> {
        let mut rows = Vec::new();
        let Some(blend) = &open.blend else {
            return rows;
        };
        let slug = &open.idea.slug;
        let fresh = blend.live().filter(|screen| screen.fresh).count();
        let news = fresh * 2 < blend.live().count();
        let tile = |screen: &mocha_core::blend::Screen| Tile {
            name: screen.label.clone(),
            note: match (screen.status, screen.fresh) {
                (Some(Status::Chosen), _) => Some("escolhida".into()),
                (_, true) if news => Some("nova nesta versão".into()),
                _ => None,
            },
            job: data::shot(&self.desk, slug, blend.version, &screen.file, screen.stamp),
            to: Place::Screen(slug.clone(), screen.file.clone()),
            marked: screen.status == Some(Status::Chosen),
        };
        let (many, single): (Vec<_>, Vec<_>) = screen::groups(blend.live())
            .into_iter()
            .partition(|group| group.screens.len() > 1);
        for group in many {
            let note = format!("{} telas", group.screens.len());
            rows.push(Row::Title(group.name.to_owned(), Some(note)));
            lay(
                &mut rows,
                group.screens.into_iter().map(tile).collect(),
                columns,
            );
        }
        let loose: Vec<Tile> = single
            .into_iter()
            .flat_map(|group| group.screens)
            .map(tile)
            .collect();
        if !loose.is_empty() {
            let name = if rows.is_empty() {
                "Telas"
            } else {
                "Outras telas"
            };
            rows.push(Row::Title(name.into(), None));
            lay(&mut rows, loose, columns);
        }
        rows
    }

    fn about(&self, open: &Open, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let told = open
            .briefing
            .iter()
            .map(|(_, body)| plain(body))
            .find(|body| !body.is_empty());
        let told =
            told.unwrap_or_else(|| "Vazio. Escreva o que você imagina, do seu jeito.".into());
        let waiting: Vec<&Comment> = open.waiting().collect();
        div()
            .id("about")
            .flex()
            .flex_col()
            .flex_none()
            .w(px(SIDE))
            .h_full()
            .overflow_y_scroll()
            .gap_6()
            .pt(px(34.))
            .pr_6()
            .pb_8()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(parts::title("Briefing", None))
                    .child(
                        div()
                            .line_height(relative(1.55))
                            .text_color(rgb(theme::GRAPHITE))
                            .child(told),
                    ),
            )
            .child(self.links(open, cx))
            .when(!waiting.is_empty(), |this| {
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .pb_3()
                                .child(parts::title("Comentários abertos", None)),
                        )
                        .children(
                            waiting
                                .into_iter()
                                .enumerate()
                                .map(|(index, one)| self.comment(index, one, open, cx)),
                        ),
                )
            })
    }

    pub fn links(&self, open: &Open, cx: &mut Context<Self>) -> Div {
        let here = match &self.place {
            Place::Leaf(_, leaf) => Some(*leaf),
            _ => None,
        };
        let all = [
            (Leaf::Briefing, Glyph::Text, open.briefing.len()),
            (Leaf::Board, Glyph::Images, open.board.len()),
            (Leaf::System, Glyph::System, open.components.len()),
            (Leaf::Notes, Glyph::Notes, 0),
        ];
        let links = all.map(|(leaf, glyph, number)| {
            let to = Place::Leaf(open.idea.slug.clone(), leaf);
            parts::row(leaf.name(), glyph, leaf.name(), here == Some(leaf))
                .when(number > 0, |this| this.child(parts::count(number)))
                .on_click(cx.listener(move |room, _, _, cx| room.go(to.clone(), cx)))
        });
        div().flex().flex_col().gap(px(2.)).children(links)
    }

    fn comment(
        &self,
        index: usize,
        comment: &Comment,
        open: &Open,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let place = Place::Screen(open.idea.slug.clone(), comment.screen.clone());
        let label = open
            .screen(&comment.screen)
            .map_or(&comment.screen, |screen| &screen.label);
        let note = format!("{label}, {}", parts::ago(&comment.created_at));
        div()
            .id(("comment", index))
            .flex()
            .gap_3()
            .py_3()
            .border_t_1()
            .border_color(rgb(theme::LINE))
            .cursor_pointer()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(22.))
                    .rounded_full()
                    .bg(rgb(theme::ACCENT_SOFT))
                    .text_size(theme::size(12.))
                    .font_bold()
                    .text_color(rgb(theme::ACCENT))
                    .child((index + 1).to_string()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(comment.text.clone())
                    .child(parts::faint(note)),
            )
            .on_click(cx.listener(move |room, _, _, cx| room.go(place.clone(), cx)))
    }
}

fn plain(markdown: &str) -> String {
    let lines = markdown.lines().map(str::trim).filter(|line| {
        !line.is_empty() && !line.starts_with(['#', '!', '|', '`', '<']) && !line.starts_with("---")
    });
    let bare = |line: &str| {
        let line = line.trim_start_matches(['-', '*', '>', ' ']);
        line.trim_start_matches("[ ]")
            .trim_start_matches("[x]")
            .replace("**", "")
            .replace('`', "")
    };
    let text = lines.map(bare).collect::<Vec<_>>().join(" ");
    if text.chars().count() <= EXCERPT {
        return text;
    }
    let cut: String = text.chars().take(EXCERPT).collect();
    let end = cut.rfind(' ').unwrap_or(cut.len());
    format!("{}…", &cut[..end])
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn the_excerpt_is_plain_text() {
        let body = "# Título\n\nO **gruvi** é preto.\n- [ ] um `item`\n![](a.png)\n";
        assert_eq!(plain(body), "O gruvi é preto.  um item");
        let long = plain(&"palavra ".repeat(100));
        assert!(long.ends_with("palavra…") && long.chars().count() <= EXCERPT + 1);
    }
}
