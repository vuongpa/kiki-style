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
use kiki_style::rules::size;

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
        .size(px(size::CHECK))
        .rounded(px(rules::radius::CHECKBOX))
        .border(px(size::CHECK_BORDER))
        .border_color(hsl(if checked {
            current.accent
        } else {
            current.boxline
        }))
        .bg(hsl(if checked {
            current.accent
        } else {
            current.surface
        }))
        .when(checked, |this| {
            this.child(icon("check", 14., hsl(current.on_accent)))
        })
}

pub fn radio(checked: bool) -> Div {
    let current = style();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size::CHECK))
        .rounded_full()
        .border(px(size::CHECK_BORDER))
        .border_color(hsl(if checked {
            current.accent
        } else {
            current.boxline
        }))
        .bg(hsl(current.surface))
        .when(checked, |this| {
            this.child(div().size(px(9.)).rounded_full().bg(hsl(current.accent)))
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
        .h(sizes.control)
        .px(px(rules::spacing::SM))
        .rounded(px(rules::radius::CONTROL))
        .text_size(sizes.text)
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
            current.accent.mix(current.on_accent, 0.24),
            current.on_accent,
        )
    } else {
        (
            current.boxline,
            current.boxline.mix(current.ink, 0.12),
            current.boxline.mix(current.ink, 0.24),
            current.surface,
        )
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .w(px(38.))
        .h(px(21.))
        .px(px(3.))
        .rounded_full()
        .bg(hsl(rest))
        .cursor_pointer()
        .hover(move |el| el.bg(hsl(hover)))
        .active(move |el| el.bg(hsl(press)))
        .when(on, |el| el.justify_end())
        .child(div().size(px(15.)).rounded_full().bg(hsl(thumb)))
}
