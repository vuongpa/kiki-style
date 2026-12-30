use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{ButtonKind, Sizes, button, hsl, icon, icon_button, style, tooltip};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                button("save", ButtonKind::Primary, sizes)
                    .child("Save")
                    .tooltip(tooltip("Write the file to disk", sizes)),
            )
            .child(
                icon_button("copy", ButtonKind::Secondary, sizes)
                    .child(icon("copy", 18., hsl(style().body)))
                    .tooltip(tooltip("Copy path", sizes)),
            )
    }
}
