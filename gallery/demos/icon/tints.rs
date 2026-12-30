use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Tone, hsl, icon};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(icon("info", 18., hsl(Tone::Accent.ink())))
            .child(icon("circle-check", 18., hsl(Tone::Success.ink())))
            .child(icon("triangle-alert", 22., hsl(Tone::Warning.ink())))
            .child(icon("circle-x", 26., hsl(Tone::Danger.ink())))
    }
}
