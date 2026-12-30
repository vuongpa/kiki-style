use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Tone, hsl, spinner};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(spinner(12., hsl(Tone::Accent.solid())))
            .child(spinner(18., hsl(Tone::Success.solid())))
            .child(spinner(24., hsl(Tone::Warning.solid())))
            .child(spinner(32., hsl(Tone::Neutral.solid())))
    }
}
