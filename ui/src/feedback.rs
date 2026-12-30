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
use gpui::TimedTransformation;
use gpui::Transformation;
use gpui::div;
use gpui::px;
use gpui::relative;
use kiki_style::rules;
use kiki_style::rules::size;

use crate::icon::icon;
use crate::sizes::Sizes;
use crate::tokens::Tone;
use crate::tokens::hsl;
use crate::tokens::style;
use crate::tokens::tones;

const SPIN_PERIOD: Duration = Duration::from_millis(1200);

const SPIN_FPS: f32 = 20.;

pub fn spinner(size: f32, tint: Hsla) -> AnyElement {
    let turn = TimedTransformation::rotation(SPIN_PERIOD, Transformation::default())
        .with_max_fps(SPIN_FPS);
    div()
        .relative()
        .flex_none()
        .mx(px(1.))
        .size(px(size))
        .child(
            icon("ring", size, tint.opacity(0.3))
                .absolute()
                .top_0()
                .left_0(),
        )
        .child(
            icon("arc", size, tint)
                .absolute()
                .top_0()
                .left_0()
                .with_timed_transformation(turn),
        )
        .into_any_element()
}

pub fn alert(tone: Tone, sizes: Sizes) -> Div {
    let mark = match tone {
        Tone::Neutral | Tone::Accent => "info",
        Tone::Success => "circle-check",
        Tone::Warning => "triangle-alert",
        Tone::Danger => "circle-x",
    };
    div()
        .flex()
        .items_start()
        .gap(px(rules::spacing::MD))
        .w_full()
        .px(px(rules::spacing::XL))
        .py(px(rules::spacing::XL))
        .rounded(px(rules::radius::MENU))
        .border_1()
        .border_color(hsl(tone.soft().mix(tone.solid(), 0.35)))
        .bg(hsl(tone.soft()))
        .text_color(hsl(style().ink))
        .text_size(sizes.text)
        .line_height(sizes.line)
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .h(sizes.line)
                .child(icon(mark, size::ICON, hsl(tone.ink()))),
        )
}

pub fn progress(fraction: f32, tone: Tone) -> Div {
    div()
        .flex_none()
        .w_full()
        .h(px(6.))
        .rounded_full()
        .overflow_hidden()
        .bg(hsl(style().soft))
        .child(
            div()
                .h_full()
                .w(relative(fraction.clamp(0., 1.)))
                .rounded_full()
                .bg(hsl(tone.solid())),
        )
}

pub fn toast(tone: Tone, message: impl Into<SharedString>, sizes: Sizes) -> Div {
    let current = tones();
    let mark = match tone {
        Tone::Neutral | Tone::Accent => "info",
        Tone::Success => "circle-check",
        Tone::Warning => "triangle-alert",
        Tone::Danger => "circle-x",
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(rules::spacing::LG))
        .w(px(340.))
        .px(px(rules::spacing::XL))
        .py(px(rules::spacing::XL))
        .rounded(px(rules::radius::MENU))
        .bg(hsl(if tone == Tone::Danger {
            current.toast_error
        } else {
            current.toast
        }))
        .text_color(hsl(current.toast_ink))
        .text_size(sizes.text)
        .line_height(sizes.line)
        .shadow_lg()
        .child(icon(mark, size::ICON, hsl(current.toast_ink)))
        .child(div().flex_1().min_w_0().child(message.into()))
}

pub fn toast_action(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    sizes: Sizes,
) -> Stateful<Div> {
    let tint = hsl(tones().toast_link);
    div()
        .id(id)
        .flex_none()
        .px(px(rules::spacing::SM))
        .rounded(px(rules::radius::CHECKBOX))
        .text_size(sizes.text)
        .text_color(tint)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |el| el.bg(tint.opacity(0.16)))
        .active(move |el| el.bg(tint.opacity(0.28)))
        .child(label.into())
}
