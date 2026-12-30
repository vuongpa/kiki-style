use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Tone, dot, hsl};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = |tone: Tone, label: &'static str| {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(dot(hsl(tone.solid())))
                .child(label)
        };
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(row(Tone::Success, "Online"))
            .child(row(Tone::Warning, "Needs input"))
            .child(row(Tone::Danger, "Failed"))
            .child(row(Tone::Neutral, "Idle"))
    }
}
