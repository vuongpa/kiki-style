use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{ButtonKind, Sizes, button};

#[derive(Default)]
pub struct Demo {
    count: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                button("add", ButtonKind::Primary, sizes)
                    .child("Add one")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
            .child(
                button("reset", ButtonKind::Secondary, sizes)
                    .child("Reset")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count = 0;
                        cx.notify();
                    })),
            )
            .child(format!("Clicked {} times", self.count))
    }
}
