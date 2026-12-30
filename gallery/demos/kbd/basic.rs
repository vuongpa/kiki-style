use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, kbd};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(kbd("Esc", sizes))
            .child(kbd("Enter", sizes))
            .child(kbd("Tab", sizes))
            .child(kbd("F2", sizes))
    }
}
