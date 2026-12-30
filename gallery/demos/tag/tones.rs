use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, Tone, tag};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(tag("Draft", Tone::Neutral, sizes))
            .child(tag("In review", Tone::Accent, sizes))
            .child(tag("Merged", Tone::Success, sizes))
            .child(tag("Waiting", Tone::Warning, sizes))
            .child(tag("Failed", Tone::Danger, sizes))
    }
}
