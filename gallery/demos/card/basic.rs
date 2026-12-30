use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{ButtonKind, Sizes, button, card, divider, hsl, style};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        card()
            .w(px(300.))
            .p(px(16.))
            .gap(px(10.))
            .child("Release notes")
            .child(
                div()
                    .text_size(sizes.small)
                    .text_color(hsl(style().mute))
                    .child("Draft saved two minutes ago."),
            )
            .child(divider())
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(button("discard", ButtonKind::Secondary, sizes).child("Discard"))
                    .child(button("publish", ButtonKind::Primary, sizes).child("Publish")),
            )
    }
}
