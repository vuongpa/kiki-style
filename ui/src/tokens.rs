use std::sync::LazyLock;
use std::sync::RwLock;

use gpui::Hsla;
use gpui::rgb;
use kiki_style::Color;
use kiki_style::Palette;

#[derive(Clone, Copy)]
pub struct Style {
    pub surface: Color,
    pub soft: Color,
    pub hover: Color,
    pub selected: Color,
    pub ink: Color,
    pub body: Color,
    pub mute: Color,
    pub line: Color,
    pub boxline: Color,
    pub check: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub del_soft: Color,
}

impl Style {
    pub fn from_palette(palette: &Palette) -> Self {
        Self {
            surface: palette.surface,
            soft: palette.soft,
            hover: palette.hover,
            selected: palette.selected,
            ink: palette.ink,
            body: palette.body,
            mute: palette.mute,
            line: palette.line,
            boxline: palette.boxline,
            check: palette.check,
            accent: palette.accent,
            accent_hover: palette.accent_hover,
            on_accent: palette.on_accent,
            danger: palette.danger,
            del_soft: palette.del_soft,
        }
    }
}

pub fn hsl(value: Color) -> Hsla {
    rgb(value.0).into()
}

static ACTIVE: LazyLock<RwLock<Style>> =
    LazyLock::new(|| RwLock::new(Style::from_palette(&kiki_style::LIGHT)));

pub fn style() -> Style {
    match ACTIVE.read() {
        Ok(current) => *current,
        Err(poisoned) => *poisoned.into_inner(),
    }
}

pub fn set_style(value: Style) {
    match ACTIVE.write() {
        Ok(mut current) => *current = value,
        Err(poisoned) => *poisoned.into_inner() = value,
    }
}
