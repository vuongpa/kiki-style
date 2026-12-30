use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, disabled, link};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .gap(px(16.))
            .child(link("docs", "Read the docs", sizes))
            .child(link("diff", "View changes", sizes))
            .child(disabled(link("off", "Not available", sizes)))
    }
}
