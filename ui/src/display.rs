use gpui::Div;
use gpui::FontWeight;
use gpui::Hsla;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use kiki_style::rules;

use crate::icon::icon;
use crate::sizes::Sizes;
use crate::tokens::Tone;
use crate::tokens::hsl;
use crate::tokens::style;

const BADGE_MAX: usize = 99;

pub fn section_label(label: impl Into<SharedString>) -> Div {
    let label: SharedString = label.into();
    div()
        .flex_none()
        .text_size(px(rules::text::SECTION_LABEL))
        .text_color(hsl(style().mute))
        .font_weight(FontWeight::NORMAL)
        .child(label)
}

pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(rules::radius::CARD))
        .bg(hsl(style().surface))
        .shadow_md()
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

pub fn tag(label: impl Into<SharedString>, tone: Tone, sizes: Sizes) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(rules::spacing::XS))
        .h(px(20. * sizes.scale))
        .px(px(rules::spacing::MD))
        .rounded(px(rules::radius::CHECKBOX))
        .bg(hsl(tone.soft()))
        .text_color(hsl(tone.ink()))
        .text_size(sizes.small - px(1.))
        .whitespace_nowrap()
        .child(label.into())
}

pub fn badge(count: usize, tone: Tone, sizes: Sizes) -> Div {
    let text = if count > BADGE_MAX {
        format!("{BADGE_MAX}+")
    } else {
        count.to_string()
    };
    let height = 16. * sizes.scale;
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(height))
        .min_w(px(height))
        .px(px(rules::spacing::XS))
        .rounded_full()
        .bg(hsl(tone.solid()))
        .text_color(hsl(match tone {
            Tone::Accent => style().on_accent,
            _ => style().surface,
        }))
        .text_size(sizes.small - px(2.))
        .line_height(px(height))
        .font_weight(FontWeight::SEMIBOLD)
        .when(count == 0, |this| this.hidden())
        .child(text)
}

pub fn kbd(keys: impl Into<SharedString>, sizes: Sizes) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(20. * sizes.scale))
        .min_w(px(20. * sizes.scale))
        .px(px(rules::spacing::SM))
        .rounded(px(rules::radius::CHECKBOX))
        .border_1()
        .border_b_2()
        .border_color(hsl(style().boxline))
        .bg(hsl(style().surface))
        .text_color(hsl(style().body))
        .text_size(sizes.small - px(1.))
        .whitespace_nowrap()
        .child(keys.into())
}

pub fn empty(message: impl Into<SharedString>, sizes: Sizes) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(rules::spacing::LG))
        .p(px(rules::spacing::XL))
        .w_full()
        .text_size(sizes.small)
        .text_color(hsl(style().mute))
        .child(icon("inbox", 32., hsl(style().check)))
        .child(message.into())
}
