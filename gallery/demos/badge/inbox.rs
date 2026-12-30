use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{ButtonKind, Sizes, Tone, badge, button};

#[derive(Default)]
pub struct Demo {
    unread: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                button("inbox", ButtonKind::Secondary, sizes)
                    .child("Inbox")
                    .child(badge(self.unread, Tone::Danger, sizes))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.unread = 0;
                        cx.notify();
                    })),
            )
            .child(
                button("arrive", ButtonKind::Primary, sizes)
                    .child("Receive a message")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.unread += 1;
                        cx.notify();
                    })),
            )
    }
}
