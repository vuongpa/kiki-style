use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, Tone, badge};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(badge(1, Tone::Neutral, sizes))
            .child(badge(8, Tone::Accent, sizes))
            .child(badge(24, Tone::Success, sizes))
            .child(badge(99, Tone::Warning, sizes))
            .child(badge(128, Tone::Danger, sizes))
    }
}
