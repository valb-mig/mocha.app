use gpui_kit::component::button::Button;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use mocha_core::project;

use super::data::{Card, Home};
use super::parts;
use super::place::Place;
use super::room::Room;
use super::rows::{Row, Tile, lay};
use super::theme;

const PAGE: f32 = 1240.;
const EDGE: f32 = 24.;
const TILE: f32 = 250.;
const GAP: f32 = 16.;
const HERO: Pixels = px(270.);

impl Room {
    pub fn home_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(home) = self.home.clone() else {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(Spinner::new())
                .into_any_element();
        };
        if home.cards.is_empty() {
            return empty(cx);
        }
        let width = f32::from(window.viewport_size().width).min(PAGE);
        let columns = (((width - 2. * EDGE + GAP) / (TILE + GAP)) as usize).max(1);
        self.arrange(columns, |_| rows(&home, columns));
        self.scroller("home", PAGE, cx)
    }

    pub fn scroller(&self, id: &'static str, widest: f32, cx: &mut Context<Self>) -> AnyElement {
        let room = cx.entity();
        let last = self.rows.len().saturating_sub(1);
        let items = list(self.list.clone(), move |index, _, cx| {
            let row = room.read(cx).rows.get(index).cloned();
            let Some(row) = row else {
                return div().into_any_element();
            };
            let body = room.update(cx, |room, cx| room.row(index, &row, cx));
            div()
                .w_full()
                .flex()
                .justify_center()
                .child(div().w_full().max_w(px(widest)).px(px(EDGE)).child(body))
                .when(index == 0, |this| this.pt(px(28.)))
                .when(index == last, |this| this.pb(px(40.)))
                .into_any_element()
        });
        div()
            .image_cache(retain_all((id, self.rows.len())))
            .id(id)
            .size_full()
            .child(items.size_full())
            .into_any_element()
    }

    fn row(&mut self, index: usize, row: &Row, cx: &mut Context<Self>) -> AnyElement {
        match row {
            Row::Hero(tile) => self.hero(tile, cx),
            Row::Title(name, note) => div()
                .pt(px(if index == 0 { 0. } else { 28. }))
                .pb_3()
                .child(parts::title(name.clone(), note.clone()))
                .into_any_element(),
            Row::Tiles(tiles, columns) => {
                let missing = columns - tiles.len();
                let shown = tiles.iter().enumerate().map(|(at, tile)| {
                    self.tile(SharedString::from(format!("tile-{index}-{at}")), tile, cx)
                });
                let shown: Vec<AnyElement> = shown.collect();
                div()
                    .flex()
                    .gap(px(GAP))
                    .pb(px(20.))
                    .children(shown)
                    .children((0..missing).map(|_| div().flex_1()))
                    .into_any_element()
            }
        }
    }

    fn tile(&mut self, id: SharedString, tile: &Tile, cx: &mut Context<Self>) -> AnyElement {
        let to = tile.to.clone();
        let edge = if tile.marked {
            theme::ACCENT
        } else {
            theme::LINE
        };
        div()
            .id(id.clone())
            .group(id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_2()
            .cursor_pointer()
            .child(
                div()
                    .w_full()
                    .aspect_ratio(16. / 10.)
                    .overflow_hidden()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(rgb(edge))
                    .bg(rgb(theme::DESK))
                    .group_hover(id, |style| style.border_color(rgb(theme::OUTLINE)))
                    .child(parts::picture(
                        tile.job.as_ref(),
                        &tile.name,
                        &self.gallery,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .font_semibold()
                            .text_size(theme::size(15.))
                            .child(tile.name.clone()),
                    )
                    .children(tile.note.clone().map(parts::faint)),
            )
            .on_click(cx.listener(move |room, _, _, cx| room.go(to.clone(), cx)))
            .into_any_element()
    }

    fn hero(&mut self, tile: &Tile, cx: &mut Context<Self>) -> AnyElement {
        let to = tile.to.clone();
        div()
            .id("hero")
            .flex()
            .h(HERO)
            .overflow_hidden()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(theme::LINE))
            .bg(rgb(theme::DESK))
            .cursor_pointer()
            .hover(|style| style.border_color(rgb(theme::OUTLINE)))
            .child(
                div()
                    .h_full()
                    .flex_none()
                    .w(relative(0.42))
                    .child(parts::picture(
                        tile.job.as_ref(),
                        &tile.name,
                        &self.gallery,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .p_6()
                    .child(
                        div()
                            .text_color(rgb(theme::FADED))
                            .child("Mexida por último"),
                    )
                    .child(
                        div()
                            .text_size(theme::size(24.))
                            .font_bold()
                            .truncate()
                            .child(tile.name.clone()),
                    )
                    .children(
                        tile.note
                            .clone()
                            .map(|note| div().text_color(rgb(theme::FADED)).child(note)),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .child(Button::new("resume").label("Abrir").small()),
                    ),
            )
            .on_click(cx.listener(move |room, _, _, cx| room.go(to.clone(), cx)))
            .into_any_element()
    }
}

fn rows(home: &Home, columns: usize) -> Vec<Row> {
    let tile = |card: &Card, name: &str| {
        let version = card
            .idea
            .versions
            .first()
            .map(|version| format!("v{version}, "));
        let note = format!(
            "{}{}",
            version.unwrap_or_default(),
            parts::ago(&card.idea.updated)
        );
        Tile {
            name: name.to_owned(),
            note: Some(note),
            job: card.cover.clone(),
            to: Place::Idea(card.idea.slug.clone()),
            marked: false,
        }
    };
    let mut rows = Vec::new();
    let (first, others) = home.cards.split_at(1);
    rows.extend(
        first
            .iter()
            .map(|card| Row::Hero(tile(card, &card.idea.name))),
    );
    if !others.is_empty() {
        rows.push(Row::Title("Recentes".into(), None));
        let recent = others
            .iter()
            .take(columns)
            .map(|card| tile(card, &card.idea.name));
        lay(&mut rows, recent.collect(), columns);
    }
    for group in &home.projects {
        let note = format!("{} ideias", group.members.len());
        rows.push(Row::Title(group.name.clone(), Some(note)));
        let members = group.members.iter().map(|index| &home.cards[*index]);
        let members = members.map(|card| tile(card, project::short(&card.idea.name, &group.name)));
        lay(&mut rows, members.collect(), columns);
    }
    let old = home
        .loose
        .iter()
        .filter(|index| **index > columns)
        .map(|index| &home.cards[*index]);
    let old: Vec<Tile> = old.map(|card| tile(card, &card.idea.name)).collect();
    if !old.is_empty() {
        rows.push(Row::Title("Outras ideias".into(), None));
        lay(&mut rows, old, columns);
    }
    rows
}

fn empty(cx: &mut Context<Room>) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .child(
            div()
                .text_size(theme::size(20.))
                .font_bold()
                .child("Nenhuma ideia ainda"),
        )
        .child(
            div()
                .text_color(rgb(theme::FADED))
                .child("Dê um nome para a primeira. O resto você conta para o agente."),
        )
        .child(
            Button::new("first")
                .label("Nova ideia")
                .on_click(cx.listener(|room, _, window, cx| room.search(window, cx))),
        )
        .into_any_element()
}
