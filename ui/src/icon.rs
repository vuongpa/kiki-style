use std::sync::LazyLock;
use std::sync::RwLock;

use gpui::Hsla;
use gpui::SharedString;
use gpui::Styled;
use gpui::Svg;
use gpui::px;
use gpui::svg;

static ICON_PREFIX: LazyLock<RwLock<SharedString>> =
    LazyLock::new(|| RwLock::new(SharedString::from("icons/")));

pub fn set_icon_prefix(prefix: impl Into<SharedString>) {
    match ICON_PREFIX.write() {
        Ok(mut current) => *current = prefix.into(),
        Err(poisoned) => *poisoned.into_inner() = prefix.into(),
    }
}

pub fn icon_prefix() -> SharedString {
    match ICON_PREFIX.read() {
        Ok(current) => current.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}

pub fn svg_icon(path: impl Into<SharedString>, size: f32, tint: Hsla) -> Svg {
    svg()
        .path(path.into())
        .size(px(size))
        .flex_none()
        .text_color(tint)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconStyle {
    Regular,
    Bold,
    Fill,
    Duotone,
}

impl IconStyle {
    fn folder(self) -> &'static str {
        match self {
            IconStyle::Regular => "",
            IconStyle::Bold => "bold/",
            IconStyle::Fill => "fill/",
            IconStyle::Duotone => "duotone/",
        }
    }
}

pub fn icon(name: &str, size: f32, tint: Hsla) -> Svg {
    styled_icon(IconStyle::Regular, name, size, tint)
}

pub fn styled_icon(style: IconStyle, name: &str, size: f32, tint: Hsla) -> Svg {
    svg_icon(
        format!("{}{}{name}", icon_prefix(), style.folder()),
        size,
        tint,
    )
}
