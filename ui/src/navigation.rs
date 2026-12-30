use std::rc::Rc;

use gpui::App;
use gpui::Div;
use gpui::ElementId;
use gpui::FontWeight;
use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Stateful;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::Window;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use gpui::transparent_black;
use kiki_style::rules;

use crate::sizes::Sizes;
use crate::tokens::hsl;
use crate::tokens::style;

pub fn segmented<T: Into<SharedString>>(
    id: impl Into<ElementId>,
    labels: impl IntoIterator<Item = T>,
    selected: usize,
    sizes: Sizes,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let current = style();
    let on_select = Rc::new(on_select);
    let items = labels.into_iter().enumerate().map(move |(index, label)| {
        let on_select = on_select.clone();
        let on = index == selected;
        div()
            .id(("kiki-segment", index))
            .flex()
            .items_center()
            .h_full()
            .px(px(rules::spacing::XL))
            .rounded(px(rules::radius::CHECKBOX))
            .cursor_pointer()
            .when(on, |el| {
                el.bg(hsl(current.surface))
                    .text_color(hsl(current.ink))
                    .font_weight(FontWeight::SEMIBOLD)
                    .shadow_sm()
            })
            .when(!on, |el| {
                el.hover(|el| el.bg(hsl(style().hover)).text_color(hsl(style().ink)))
                    .active(|el| el.bg(hsl(style().selected)))
            })
            .on_click(move |_, window, cx| on_select(index, window, cx))
            .child(label.into())
    });
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.))
        .h(px(29. * sizes.scale))
        .p(px(2.))
        .rounded(px(rules::radius::CONTROL))
        .bg(hsl(current.soft))
        .text_size(sizes.small)
        .text_color(hsl(current.body))
        .whitespace_nowrap()
        .children(items)
}

pub fn tabs<T: Into<SharedString>>(
    id: impl Into<ElementId>,
    labels: impl IntoIterator<Item = T>,
    selected: usize,
    sizes: Sizes,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let current = style();
    let on_select = Rc::new(on_select);
    let items = labels.into_iter().enumerate().map(move |(index, label)| {
        let on_select = on_select.clone();
        let on = index == selected;
        div()
            .id(("kiki-tab", index))
            .flex()
            .items_center()
            .h_full()
            .px(px(rules::spacing::MD))
            .border_b_2()
            .border_color(if on {
                hsl(current.accent)
            } else {
                transparent_black()
            })
            .cursor_pointer()
            .when(on, |el| {
                el.text_color(hsl(current.ink))
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .when(!on, |el| {
                el.hover(|el| el.bg(hsl(style().hover)).text_color(hsl(style().ink)))
                    .active(|el| el.bg(hsl(style().selected)))
            })
            .on_click(move |_, window, cx| on_select(index, window, cx))
            .child(label.into())
    });
    div()
        .id(id)
        .flex()
        .flex_none()
        .w_full()
        .gap(px(rules::spacing::XS))
        .h(sizes.tabs)
        .border_b_1()
        .border_color(hsl(current.line))
        .text_size(sizes.small)
        .text_color(hsl(current.mute))
        .whitespace_nowrap()
        .children(items)
}
