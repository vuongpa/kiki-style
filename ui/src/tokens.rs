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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

#[derive(Clone, Copy)]
pub struct Tones {
    pub popup: Color,
    pub link: Color,
    pub success: Color,
    pub success_soft: Color,
    pub success_ink: Color,
    pub warning: Color,
    pub warning_soft: Color,
    pub warning_ink: Color,
    pub toast: Color,
    pub toast_error: Color,
    pub toast_ink: Color,
    pub toast_link: Color,
}

impl Tones {
    pub fn from_palette(palette: &Palette) -> Self {
        Self {
            popup: palette.popup,
            link: palette.link,
            success: palette.green,
            success_soft: palette.add_soft,
            success_ink: palette.add_ink,
            warning: palette.warn,
            warning_soft: palette.warn_soft,
            warning_ink: palette.warn_ink,
            toast: palette.toast,
            toast_error: palette.toast_error,
            toast_ink: palette.toast_ink,
            toast_link: palette.toast_link,
        }
    }
}

impl Tone {
    pub fn solid(self) -> Color {
        match self {
            Tone::Neutral => style().mute,
            Tone::Accent => style().accent,
            Tone::Success => tones().success,
            Tone::Warning => tones().warning,
            Tone::Danger => style().danger,
        }
    }

    pub fn soft(self) -> Color {
        match self {
            Tone::Neutral => style().soft,
            Tone::Accent => style().selected,
            Tone::Success => tones().success_soft,
            Tone::Warning => tones().warning_soft,
            Tone::Danger => style().del_soft,
        }
    }

    pub fn ink(self) -> Color {
        match self {
            Tone::Neutral => style().body,
            Tone::Accent => tones().link,
            Tone::Success => tones().success_ink,
            Tone::Warning => tones().warning_ink,
            Tone::Danger => style().danger,
        }
    }
}

static TONES: LazyLock<RwLock<Tones>> =
    LazyLock::new(|| RwLock::new(Tones::from_palette(&kiki_style::LIGHT)));

pub fn tones() -> Tones {
    match TONES.read() {
        Ok(current) => *current,
        Err(poisoned) => *poisoned.into_inner(),
    }
}

pub fn set_tones(value: Tones) {
    match TONES.write() {
        Ok(mut current) => *current = value,
        Err(poisoned) => *poisoned.into_inner() = value,
    }
}

pub fn set_theme(palette: &Palette) {
    set_style(Style::from_palette(palette));
    set_tones(Tones::from_palette(palette));
}
