use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{Sizes, link};

#[derive(Default)]
pub struct Demo {
    expanded: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let label = if self.expanded { "Show less" } else { "Show more" };
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .child("Three files changed.")
            .children(self.expanded.then(|| {
                div()
                    .flex()
                    .flex_col()
                    .child("src/lib.rs")
                    .child("src/palette.rs")
                    .child("README.md")
            }))
            .child(
                link("more", label, sizes).on_click(cx.listener(|this, _, _, cx| {
                    this.expanded = !this.expanded;
                    cx.notify();
                })),
            )
    }
}
