use std::time::Duration;

use gpui::AnyElement;
use gpui::Hsla;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Styled;
use gpui::TimedTransformation;
use gpui::Transformation;
use gpui::div;
use gpui::px;

use crate::icon::icon;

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
