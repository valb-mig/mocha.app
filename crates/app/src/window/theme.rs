use std::borrow::Cow;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;

pub const TEXT: &str = "Schibsted Grotesk";
pub const CODE: &str = "JetBrains Mono";

pub const DESK: u32 = 0x0F0D0B;
pub const PAPER: u32 = 0x191613;
pub const HOVER: u32 = 0x282320;
pub const LINE: u32 = 0x332D28;
pub const OUTLINE: u32 = 0x7A6F64;
pub const INK: u32 = 0xF0EBE4;
pub const GRAPHITE: u32 = 0xCBC2B7;
pub const FADED: u32 = 0x9C9084;
pub const ACCENT: u32 = 0xE0A370;
pub const ACCENT_SOFT: u32 = 0x3A2817;
pub const FILL: u32 = 0xD08A4E;
pub const PRESSED: u32 = 0xBC783E;
pub const ON_FILL: u32 = 0x1A120C;
pub const VEIL: u32 = 0x0F0D0BA6;
pub const CLOSING: u32 = 0xC42B1C;
pub const CLOSED: u32 = 0xFFFFFF;

const BODY: f32 = 16.;

const FONTS: [&[u8]; 5] = [
    include_bytes!("../../../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../../assets/fonts/SchibstedGrotesk-Regular.ttf"),
    include_bytes!("../../../../assets/fonts/SchibstedGrotesk-Medium.ttf"),
    include_bytes!("../../../../assets/fonts/SchibstedGrotesk-SemiBold.ttf"),
    include_bytes!("../../../../assets/fonts/SchibstedGrotesk-Bold.ttf"),
];

pub fn install(cx: &mut App) {
    let fonts = FONTS.map(Cow::Borrowed).to_vec();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("mocha: {error}");
    }
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, paint);
}

pub const fn size(side: f32) -> Rems {
    rems(side / BODY)
}

pub fn font(family: &'static str, weight: FontWeight) -> Font {
    Font {
        family: family.into(),
        weight,
        ..Default::default()
    }
}

fn paint(theme: &mut Theme) {
    let solid = |color: u32| rgb(color).into();
    theme.font_family = TEXT.into();
    theme.mono_font_family = CODE.into();
    theme.font_size = px(BODY);
    theme.mono_font_size = px(13.);
    theme.radius = px(6.);
    theme.radius_lg = px(10.);
    theme.window_radius = px(10.);
    theme.title_bar = solid(DESK);
    theme.title_bar_border = solid(LINE);
    theme.background = solid(PAPER);
    theme.foreground = solid(INK);
    theme.muted = solid(DESK);
    theme.muted_foreground = solid(FADED);
    theme.border = solid(LINE);
    theme.accent = solid(HOVER);
    theme.accent_foreground = solid(INK);
    theme.selection = solid(ACCENT_SOFT);
    theme.ring = solid(ACCENT);
    theme.primary = solid(FILL);
    theme.primary_hover = solid(PRESSED);
    theme.primary_active = solid(PRESSED);
    theme.primary_foreground = solid(ON_FILL);
    theme.button_primary = solid(FILL);
    theme.button_primary_hover = solid(PRESSED);
    theme.button_primary_active = solid(PRESSED);
    theme.button_primary_foreground = solid(ON_FILL);
    theme.link = solid(ACCENT);
    theme.input = solid(LINE);
    theme.popover = solid(PAPER);
    theme.popover_foreground = solid(INK);
}
