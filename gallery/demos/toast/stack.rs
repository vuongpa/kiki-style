use std::time::Duration;

use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{ButtonKind, Sizes, Tone, button, toast, toast_action};

#[derive(Default)]
pub struct Demo {
    next: usize,
    shown: Vec<usize>,
}

impl Demo {
    fn push(&mut self, cx: &mut Context<Self>) {
        self.next += 1;
        let id = self.next;
        self.shown.push(id);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(4)).await;
            this.update(cx, |this, cx| this.dismiss(id, cx))
        })
        .detach();
    }

    fn dismiss(&mut self, id: usize, cx: &mut Context<Self>) {
        self.shown.retain(|shown| *shown != id);
        cx.notify();
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let toasts = self.shown.iter().rev().take(3).map(|&id| {
            toast(Tone::Success, format!("Build {id} finished"), sizes).child(
                toast_action(("close", id), "Close", sizes)
                    .on_click(cx.listener(move |this, _, _, cx| this.dismiss(id, cx))),
            )
        });
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12.))
            .child(
                button("push", ButtonKind::Primary, sizes)
                    .child("Show a toast")
                    .on_click(cx.listener(|this, _, _, cx| this.push(cx))),
            )
            .children(toasts)
    }
}
