use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Tone, progress};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(progress(0.3, Tone::Accent))
            .child(progress(1.0, Tone::Success))
            .child(progress(0.75, Tone::Warning))
            .child(progress(0.95, Tone::Danger))
    }
}
