use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{ButtonKind, Sizes, button};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let compact = Sizes::new(12., 12., 11., true, None);
        let regular = Sizes::default();
        let large = Sizes::new(16., 15., 14., false, None);
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(button("small", ButtonKind::Primary, compact).child("Text 12"))
            .child(button("regular", ButtonKind::Primary, regular).child("Text 14"))
            .child(button("large", ButtonKind::Primary, large).child("Text 16"))
    }
}
