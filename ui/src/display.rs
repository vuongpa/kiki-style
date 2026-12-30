use gpui::Div;
use gpui::FontWeight;
use gpui::Hsla;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::div;
use gpui::px;
use kiki_style::rules;

use crate::tokens::hsl;
use crate::tokens::style;

pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(rules::radius::CARD))
        .bg(hsl(style().surface))
        .shadow_md()
}

pub fn section_label(label: impl Into<SharedString>) -> Div {
    let label: SharedString = label.into();
    div()
        .flex_none()
        .text_size(px(rules::text::SECTION_LABEL))
        .text_color(hsl(style().mute))
        .font_weight(FontWeight::NORMAL)
        .child(label)
}

pub fn dot(tint: Hsla) -> Div {
    div()
        .flex_none()
        .mx(px(3.))
        .size(px(8.))
        .rounded_full()
        .bg(tint)
}

pub fn ellipsis() -> Div {
    div()
        .min_w_0()
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
}
