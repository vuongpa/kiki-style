use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, divider_vertical, link};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(link("edit", "Edit", sizes))
            .child(divider_vertical())
            .child(link("share", "Share", sizes))
            .child(divider_vertical())
            .child(link("archive", "Archive", sizes))
    }
}
