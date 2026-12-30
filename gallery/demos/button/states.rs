use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{ButtonKind, Sizes, Tone, button, disabled, hsl, spinner, style, toggle_on};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(disabled(
                button("off-primary", ButtonKind::Primary, sizes).child("Disabled"),
            ))
            .child(disabled(
                button("off-secondary", ButtonKind::Secondary, sizes).child("Disabled"),
            ))
            .child(toggle_on(
                button("on", ButtonKind::Secondary, sizes).child("Selected"),
            ))
            .child(disabled(
                button("busy", ButtonKind::Secondary, sizes)
                    .child(spinner(12., hsl(Tone::Accent.solid())))
                    .child(div().text_color(hsl(style().ink)).child("Saving")),
            ))
    }
}
