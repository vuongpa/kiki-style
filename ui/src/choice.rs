use gpui::Div;
use gpui::ElementId;
use gpui::InteractiveElement;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Stateful;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use kiki_style::Color;
use kiki_style::rules;

use crate::icon::icon;
use crate::sizes::Sizes;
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

pub fn choice(
    id: impl Into<ElementId>,
    mark: impl IntoElement,
    label: impl Into<SharedString>,
    sizes: Sizes,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(rules::spacing::MD))
        .h(px(26. * sizes.scale))
        .px(px(rules::spacing::SM))
        .rounded(px(rules::radius::CONTROL))
        .text_size(sizes.small)
        .text_color(hsl(style().ink))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|el| el.bg(hsl(style().hover)))
        .active(|el| el.bg(hsl(style().selected)))
        .child(mark)
        .child(label.into())
}

pub fn switch(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    let current = style();
    let (rest, hover, press, thumb): (Color, Color, Color, Color) = if on {
        (
            current.accent,
            current.accent_hover,
            current.accent.mix(current.ink, 0.28),
            current.on_accent,
        )
    } else {
        (
            current.check,
            current.check.mix(current.ink, 0.18),
            current.check.mix(current.ink, 0.32),
            current.surface,
        )
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .w(px(30.))
        .h(px(18.))
        .px(px(2.))
        .rounded_full()
        .bg(hsl(rest))
        .cursor_pointer()
        .hover(move |el| el.bg(hsl(hover)))
        .active(move |el| el.bg(hsl(press)))
        .when(on, |el| el.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(hsl(thumb)))
}
