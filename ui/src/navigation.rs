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
use kiki_style::rules::size;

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
    let labels: Vec<SharedString> = labels.into_iter().map(Into::into).collect();
    let last = labels.len().saturating_sub(1);
    let inner = px(rules::radius::BUTTON - 1.);
    let items = labels.into_iter().enumerate().map(move |(index, label)| {
        let on_select = on_select.clone();
        let on = index == selected;
        div()
            .id(("kiki-segment", index))
            .flex()
            .items_center()
            .h_full()
            .px(px(rules::spacing::XL))
            .when(index == 0, |el| el.rounded_l(inner))
            .when(index == last, |el| el.rounded_r(inner))
            .when(index > 0, |el| {
                el.border_l_1().border_color(hsl(current.boxline))
            })
            .cursor_pointer()
            .when(on, |el| {
                el.bg(hsl(current.selected))
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .when(!on, |el| {
                el.hover(|el| el.bg(hsl(style().hover)))
                    .active(|el| el.bg(hsl(style().selected)))
            })
            .on_click(move |_, window, cx| on_select(index, window, cx))
            .child(label)
    });
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .h(sizes.control)
        .rounded(px(rules::radius::BUTTON))
        .border_1()
        .border_color(hsl(current.boxline))
        .bg(hsl(current.surface))
        .text_size(sizes.text)
        .text_color(hsl(current.ink))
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
            .px(px(16.))
            .border_b(px(size::TAB_BAR))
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
        .text_size(sizes.text)
        .text_color(hsl(current.body))
        .whitespace_nowrap()
        .children(items)
}
