use mocha_infra::cover::Job;

use super::place::Place;

#[derive(Clone)]
pub struct Tile {
    pub name: String,
    pub note: Option<String>,
    pub job: Option<Job>,
    pub to: Place,
    pub marked: bool,
}

#[derive(Clone)]
pub enum Row {
    Hero(Tile),
    Title(String, Option<String>),
    Tiles(Vec<Tile>, usize),
}

pub fn lay(rows: &mut Vec<Row>, tiles: Vec<Tile>, columns: usize) {
    rows.extend(
        tiles
            .chunks(columns.max(1))
            .map(|some| Row::Tiles(some.to_vec(), columns)),
    );
}
