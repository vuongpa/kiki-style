use gpui::Div;
use gpui::Styled;
use gpui::div;
use gpui::px;

use crate::tokens::hsl;
use crate::tokens::style;

pub fn divider() -> Div {
    div().flex_none().w_full().h(px(1.)).bg(hsl(style().line))
}

pub fn divider_vertical() -> Div {
    div()
        .flex_none()
        .self_stretch()
        .w(px(1.))
        .min_h(px(12.))
        .bg(hsl(style().line))
}
