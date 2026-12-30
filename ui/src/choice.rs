use gpui::Div;
use gpui::ParentElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use kiki_style::rules;

use crate::icon::icon;
use crate::tokens::hsl;
use crate::tokens::style;

pub fn checkbox(checked: bool) -> Div {
    let current = style();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(14.))
        .rounded(px(rules::radius::CHECKBOX))
        .border_1()
        .border_color(hsl(if checked {
            current.accent
        } else {
            current.check
        }))
        .bg(hsl(if checked {
            current.accent
        } else {
            current.surface
        }))
        .when(checked, |this| {
            this.child(icon("check", 11., hsl(current.on_accent)))
        })
}

pub fn radio(checked: bool) -> Div {
    let current = style();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(14.))
        .rounded_full()
        .border_1()
        .border_color(hsl(if checked {
            current.accent
        } else {
            current.check
        }))
        .bg(hsl(current.surface))
        .when(checked, |this| {
            this.child(div().size(px(8.)).rounded_full().bg(hsl(current.accent)))
        })
}
