mod board;
mod briefing;
mod composer;
mod controls;
mod covers;
mod data;
mod editor;
mod frame;
mod glyph;
mod header;
mod home;
mod idea;
mod leaf;
mod palette;
mod parts;
mod place;
mod review;
mod room;
mod rows;
mod screen;
mod stage;
mod theme;
mod viewer;

use gpui_kit::component::{Root, TitleBar, set_locale};
use gpui_kit::*;
use mocha_infra::frame::Frames;
use mocha_infra::os;

use crate::desk::Desk;
pub use place::Place;
use room::Room;

const NAME: &str = "mocha";

actions!(mocha, [Quit]);

pub fn run(desk: Desk, first: Place) {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            set_locale("pt-BR");
            theme::install(cx);
            room::bind(cx);
            palette::bind(cx);
            composer::bind(cx);
            editor::bind(cx);
            viewer::bind(cx);
            cx.bind_keys([KeyBinding::new("ctrl-q", Quit, None)]);
            cx.on_action(|_: &Quit, cx| {
                for window in cx.windows() {
                    window
                        .update(cx, |_, window, _| window.remove_window())
                        .ok();
                }
            });
            let closing = desk.clone();
            cx.on_window_closed(move |cx, _| {
                if cx.windows().is_empty() {
                    closing.close();
                    cx.quit();
                }
            })
            .detach();
            open(desk, first, cx);
        });
}

fn open(desk: Desk, first: Place, cx: &mut App) {
    let frames = Frames::new(&os::data().join(NAME));
    let (display_id, window_bounds) = frame::place(frames.load(), cx).unzip();
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(NAME.into()),
            ..TitleBar::title_bar_options()
        }),
        window_bounds,
        display_id: display_id.flatten(),
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some(NAME.into()),
        window_min_size: Some(size(px(760.), px(480.))),
        ..TitleBar::window_options()
    };
    cx.open_window(options, |window, cx| {
        let room = cx.new(|cx| Room::new(desk, frames, first, window, cx));
        cx.new(|cx| Root::new(room, window, cx))
    })
    .detach_and_log_err(cx);
}
