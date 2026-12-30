use gpui::Div;
use gpui::Styled;
use gpui::div;
use gpui::px;
use kiki_style::rules;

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
