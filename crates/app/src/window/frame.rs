use std::rc::Rc;

use gpui_kit::*;
use mocha_core::frame::{Area, Frame};

pub fn now(window: &Window, cx: &App) -> Frame {
    let bounds = window.inner_window_bounds();
    let tiling = !window.window_controls().minimize;
    Frame {
        area: area(bounds.get_bounds()),
        maximized: !tiling && matches!(bounds, WindowBounds::Maximized(_)),
        screen: window.display(cx).and_then(|display| name(&*display)),
    }
}

pub fn place(kept: Option<Frame>, cx: &App) -> Option<(Option<DisplayId>, WindowBounds)> {
    let screens = cx.displays();
    let main = cx.primary_display();
    let back = kept.and_then(|frame| {
        let known = |screen: &&Rc<dyn PlatformDisplay>| name(&***screen) == frame.screen;
        let screen = screens.iter().find(known)?;
        let room = area(screen.visible_bounds());
        let area = match main {
            Some(_) => frame.area,
            None => frame.area.centered(room),
        };
        let bounds = bounds(area.within(room)?);
        let bounds = match frame.maximized {
            true => WindowBounds::Maximized(bounds),
            false => WindowBounds::Windowed(bounds),
        };
        Some((main.is_some().then(|| screen.id()), bounds))
    });
    back.or_else(|| {
        let least = |screen: &&Rc<dyn PlatformDisplay>| {
            let size = screen.visible_bounds().size;
            f32::from(size.width) as u32 * f32::from(size.height) as u32
        };
        let id = main.as_ref().map(|screen| screen.id());
        let screen = main.or_else(|| screens.iter().min_by_key(least).cloned())?;
        let first = Area::first(area(screen.visible_bounds()));
        Some((id, WindowBounds::Windowed(bounds(first))))
    })
}

fn name(screen: &dyn PlatformDisplay) -> Option<String> {
    screen.uuid().ok().map(|id| id.to_string())
}

fn area(bounds: Bounds<Pixels>) -> Area {
    Area {
        x: bounds.origin.x.into(),
        y: bounds.origin.y.into(),
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}

fn bounds(area: Area) -> Bounds<Pixels> {
    Bounds::new(
        point(px(area.x), px(area.y)),
        size(px(area.width), px(area.height)),
    )
}
