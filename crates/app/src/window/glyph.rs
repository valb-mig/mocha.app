use gpui_kit::component::Icon;
use gpui_kit::*;

use super::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Back,
    Check,
    Close,
    Desktop,
    Down,
    Edit,
    External,
    Fit,
    Folder,
    Gear,
    Idea,
    Images,
    Link,
    Motion,
    Newfolder,
    Next,
    Notes,
    Phone,
    Plus,
    Review,
    Right,
    Screen,
    Search,
    Sidebar,
    System,
    Tablet,
    Text,
    Trash,
    Undo,
}

impl Glyph {
    pub fn icon(self, side: f32, color: u32) -> Icon {
        Icon::from(self)
            .size(theme::size(side))
            .text_color(rgb(color))
    }
}

impl From<Glyph> for Icon {
    fn from(glyph: Glyph) -> Self {
        Icon::empty().data(match glyph {
            Glyph::Back => include_bytes!("../../../../assets/icons/back.svg").as_slice(),
            Glyph::Check => include_bytes!("../../../../assets/icons/check.svg"),
            Glyph::Close => include_bytes!("../../../../assets/icons/close.svg"),
            Glyph::Desktop => include_bytes!("../../../../assets/icons/desktop.svg"),
            Glyph::Down => include_bytes!("../../../../assets/icons/down.svg"),
            Glyph::Edit => include_bytes!("../../../../assets/icons/edit.svg"),
            Glyph::External => include_bytes!("../../../../assets/icons/external.svg"),
            Glyph::Fit => include_bytes!("../../../../assets/icons/fit.svg"),
            Glyph::Folder => include_bytes!("../../../../assets/icons/folder.svg"),
            Glyph::Gear => include_bytes!("../../../../assets/icons/gear.svg"),
            Glyph::Idea => include_bytes!("../../../../assets/icons/idea.svg"),
            Glyph::Images => include_bytes!("../../../../assets/icons/images.svg"),
            Glyph::Link => include_bytes!("../../../../assets/icons/link.svg"),
            Glyph::Newfolder => include_bytes!("../../../../assets/icons/newfolder.svg"),
            Glyph::Motion => include_bytes!("../../../../assets/icons/motion.svg"),
            Glyph::Next => include_bytes!("../../../../assets/icons/next.svg"),
            Glyph::Notes => include_bytes!("../../../../assets/icons/notes.svg"),
            Glyph::Phone => include_bytes!("../../../../assets/icons/phone.svg"),
            Glyph::Plus => include_bytes!("../../../../assets/icons/plus.svg"),
            Glyph::Review => include_bytes!("../../../../assets/icons/review.svg"),
            Glyph::Right => include_bytes!("../../../../assets/icons/right.svg"),
            Glyph::Screen => include_bytes!("../../../../assets/icons/screen.svg"),
            Glyph::Search => include_bytes!("../../../../assets/icons/search.svg"),
            Glyph::Sidebar => include_bytes!("../../../../assets/icons/sidebar.svg"),
            Glyph::System => include_bytes!("../../../../assets/icons/system.svg"),
            Glyph::Tablet => include_bytes!("../../../../assets/icons/tablet.svg"),
            Glyph::Text => include_bytes!("../../../../assets/icons/text.svg"),
            Glyph::Trash => include_bytes!("../../../../assets/icons/trash.svg"),
            Glyph::Undo => include_bytes!("../../../../assets/icons/undo.svg"),
        })
    }
}
