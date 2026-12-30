use gpui::App;
use gpui::Div;
use gpui::Entity;
use gpui::InteractiveElement;
use gpui::MouseButton;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::Window;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use gpui_base::input::InputBase;
use gpui_base::input::InputEditorStyle;
use gpui_base::input::InputState;
use kiki_style::rules;

use crate::button::ButtonKind;
use crate::button::icon_button;
use crate::icon::icon;
use crate::sizes::Sizes;
use crate::tokens::hsl;
use crate::tokens::style;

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
    input_box(sizes).flex_col().justify_center().items_stretch()
}

pub fn input_slot(height: f32) -> Div {
    div().flex().flex_col().flex_1().min_w_0().h(px(height))
}

pub fn text_input(
    state: &Entity<InputState>,
    clearable: bool,
    sizes: Sizes,
    window: &Window,
    cx: &mut App,
) -> InputBase {
    let current = style();
    state.update(cx, |input, _| {
        input.set_editor_style(InputEditorStyle {
            foreground: hsl(current.ink),
            muted_foreground: hsl(current.mute),
            background: hsl(current.surface),
            border: hsl(current.boxline),
            selection: hsl(current.accent).opacity(0.25),
            caret: hsl(current.ink),
            ..Default::default()
        });
    });
    let input = state.read(cx);
    let presentation = input.presentation();
    let focused = presentation.focus_handle().is_focused(window);
    let disabled = presentation.is_disabled();
    let clear = clearable && input.is_editable() && input.text().len() > 0;
    let target = state.clone();
    let cleared = state.clone();
    InputBase::new(("kiki-input", state.entity_id()))
        .focused(focused)
        .disabled(disabled)
        .flex()
        .items_center()
        .gap(px(rules::spacing::SM))
        .h(px(29. * sizes.scale))
        .w_full()
        .min_w_0()
        .px(px(9.))
        .rounded(px(rules::radius::INPUT))
        .border_1()
        .border_color(hsl(if focused {
            current.accent
        } else {
            current.boxline
        }))
        .bg(hsl(current.surface))
        .text_size(sizes.small)
        .line_height(sizes.line)
        .text_color(hsl(current.ink))
        .when(disabled, |this| this.opacity(rules::DISABLED_OPACITY))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if !window.default_prevented() {
                target.update(cx, |input, cx| input.focus(window, cx));
                window.prevent_default();
            }
        })
        .child(div().flex_1().min_w_0().child(state.clone()))
        .when(clear, |this| {
            this.child(
                icon_button(
                    ("kiki-clear", state.entity_id()),
                    ButtonKind::Secondary,
                    sizes,
                )
                .size(px(20.))
                .mr(px(-4.))
                .child(icon("close", 12., hsl(current.mute)))
                .on_click(move |_, window, cx| {
                    cleared.update(cx, |input, cx| {
                        input.clean(window, cx);
                        input.focus(window, cx);
                    });
                }),
            )
        })
}
