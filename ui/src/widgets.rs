use std::sync::LazyLock;
use std::sync::RwLock;
use std::time::Duration;

use gpui::AnyElement;
use gpui::Div;
use gpui::ElementId;
use gpui::FontWeight;
use gpui::Hsla;
use gpui::InteractiveElement;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Stateful;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::Svg;
use gpui::TimedTransformation;
use gpui::Transformation;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use gpui::svg;
use kiki_style::Color;
use kiki_style::rules;

use crate::tokens::hsl;
use crate::tokens::style;
use crate::sizes::Sizes;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Danger,
}

const SPIN_PERIOD: Duration = Duration::from_millis(1200);
const SPIN_FPS: f32 = 20.;
const ACCENT_PRESS_MIX: f32 = 0.14;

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

pub fn icon(name: &str, size: f32, tint: Hsla) -> Svg {
    svg_icon(format!("{}{name}", icon_prefix()), size, tint)
}

pub fn spinner(size: f32, tint: Color) -> AnyElement {
    let turn = TimedTransformation::rotation(SPIN_PERIOD, Transformation::default())
        .with_max_fps(SPIN_FPS);
    div()
        .relative()
        .flex_none()
        .mx(px(1.))
        .size(px(size))
        .child(
            icon("ring", size, hsl(tint).opacity(0.3))
                .absolute()
                .top_0()
                .left_0(),
        )
        .child(
            icon("arc", size, hsl(tint))
                .absolute()
                .top_0()
                .left_0()
                .with_timed_transformation(turn),
        )
        .into_any_element()
}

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
            .hover(|el| {
                el
                    .bg(hsl(style().hover))
                    .border_color(hsl(style().line))
            })
            .active(|el| el.bg(hsl(style().selected))),
        ButtonKind::Danger => base
            .bg(hsl(style().del_soft))
            .text_color(hsl(style().danger))
            .hover(|el| el.bg(danger_hover()))
            .active(|el| el.bg(danger_press())),
    }
}

pub fn icon_button(
    id: impl Into<ElementId>,
    kind: ButtonKind,
    sizes: Sizes,
) -> Stateful<Div> {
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
            .hover(|el| {
                el
                    .bg(hsl(style().hover))
                    .text_color(hsl(style().ink))
            })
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
        .hover(|el| {
            el
                .bg(hsl(style().hover))
                .text_color(hsl(style().ink))
        })
        .active(|el| el.bg(hsl(style().selected)))
        .child(label)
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

pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(rules::radius::CARD))
        .bg(hsl(style().surface))
        .shadow_md()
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
        .hover(|el| {
            el
                .underline()
                .text_color(hsl(style().accent_hover))
        })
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

pub fn dot(tint: Hsla) -> Div {
    div()
        .flex_none()
        .mx(px(3.))
        .size(px(8.))
        .rounded_full()
        .bg(tint)
}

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
        .bg(hsl(if checked { current.accent } else { current.surface }))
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
            this.child(
                div()
                    .size(px(8.))
                    .rounded_full()
                    .bg(hsl(current.accent)),
            )
        })
}

pub fn input_box(sizes: Sizes) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(29. * sizes.scale))
        .px(px(9.))
        .rounded(px(rules::radius::INPUT))
        .border_1()
        .border_color(hsl(style().boxline))
        .bg(hsl(style().surface))
}

pub fn field_box(sizes: Sizes) -> Div {
    input_box(sizes)
        .flex_col()
        .justify_center()
        .items_stretch()
}

pub fn input_slot(height: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h(px(height))
}

pub fn ellipsis() -> Div {
    div()
        .min_w_0()
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
}