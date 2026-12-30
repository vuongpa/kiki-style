use gpui::Div;
use gpui::ElementId;
use gpui::FontWeight;
use gpui::Hsla;
use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Stateful;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::px;
use kiki_style::Color;
use kiki_style::rules;

use crate::sizes::Sizes;
use crate::tokens::hsl;
use crate::tokens::style;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Danger,
}

const ACCENT_PRESS_MIX: f32 = 0.14;

fn danger_hover() -> Hsla {
    let current = style();
    hsl(rules::danger_hover(current.del_soft, current.danger))
}

fn danger_press() -> Hsla {
    let current = style();
    hsl(rules::danger_press(current.del_soft, current.danger))
}

fn primary_press() -> Hsla {
    hsl(style().accent.mix(Color::BLACK, ACCENT_PRESS_MIX))
}

pub fn button(id: impl Into<ElementId>, kind: ButtonKind, sizes: Sizes) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(rules::spacing::SM))
        .h(px(26. * sizes.scale))
        .px(px(14.))
        .rounded(px(rules::radius::BUTTON))
        .text_size(sizes.small)
        .font_weight(FontWeight::NORMAL)
        .whitespace_nowrap()
        .cursor_pointer();
    match kind {
        ButtonKind::Primary => base
            .bg(hsl(style().accent))
            .text_color(hsl(style().on_accent))
            .hover(|el| el.bg(hsl(style().accent_hover)))
            .active(|el| el.bg(primary_press())),
        ButtonKind::Secondary => base
            .bg(hsl(style().surface))
            .border_1()
            .border_color(hsl(style().boxline))
            .text_color(hsl(style().ink))
            .hover(|el| el.bg(hsl(style().hover)).border_color(hsl(style().line)))
            .active(|el| el.bg(hsl(style().selected))),
        ButtonKind::Danger => base
            .bg(hsl(style().del_soft))
            .text_color(hsl(style().danger))
            .hover(|el| el.bg(danger_hover()))
            .active(|el| el.bg(danger_press())),
    }
}

pub fn icon_button(id: impl Into<ElementId>, kind: ButtonKind, sizes: Sizes) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(26. * sizes.scale))
        .rounded(px(rules::radius::BUTTON))
        .cursor_pointer();
    match kind {
        ButtonKind::Primary => base
            .bg(hsl(style().accent))
            .text_color(hsl(style().on_accent))
            .hover(|el| el.bg(hsl(style().accent_hover)))
            .active(|el| el.bg(primary_press())),
        ButtonKind::Secondary => base
            .text_color(hsl(style().body))
            .hover(|el| el.bg(hsl(style().hover)).text_color(hsl(style().ink)))
            .active(|el| el.bg(hsl(style().selected))),
        ButtonKind::Danger => base
            .bg(hsl(style().del_soft))
            .text_color(hsl(style().danger))
            .hover(|el| el.bg(danger_hover()))
            .active(|el| el.bg(danger_press())),
    }
}

pub fn toggle_on(el: Stateful<Div>) -> Stateful<Div> {
    el.bg(hsl(style().selected))
        .text_color(hsl(style().accent))
        .font_weight(FontWeight::NORMAL)
}

pub fn disabled(el: Stateful<Div>) -> Stateful<Div> {
    el.opacity(rules::DISABLED_OPACITY)
        .cursor_default()
        .child(div().absolute().inset_0().block_mouse_except_scroll())
}

pub fn pill(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    sizes: Sizes,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .px(px(9.))
        .py(px(3.))
        .rounded_full()
        .bg(hsl(style().soft))
        .text_color(hsl(style().body))
        .text_size(sizes.small)
        .cursor_pointer()
        .hover(|el| el.bg(hsl(style().hover)).text_color(hsl(style().ink)))
        .active(|el| el.bg(hsl(style().selected)))
        .child(label)
}

pub fn link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    sizes: Sizes,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .text_color(hsl(style().accent))
        .text_size(sizes.small)
        .cursor_pointer()
        .hover(|el| el.underline().text_color(hsl(style().accent_hover)))
        .child(label.into())
}

pub fn tool(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(30.))
        .h(px(28.))
        .rounded(px(rules::radius::INPUT))
        .cursor_pointer()
        .hover(|el| el.bg(hsl(style().hover)))
        .active(|el| el.bg(hsl(style().selected)))
}
