use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{ButtonKind, Sizes, button};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(button("primary", ButtonKind::Primary, sizes).child("Primary"))
            .child(button("secondary", ButtonKind::Secondary, sizes).child("Secondary"))
            .child(button("danger", ButtonKind::Danger, sizes).child("Delete"))
    }
}
