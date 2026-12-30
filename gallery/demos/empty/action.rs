use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{ButtonKind, Sizes, button, card, empty, link};

#[derive(Default)]
pub struct Demo {
    notes: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        if self.notes == 0 {
            return empty("No notes in this workspace", sizes).child(
                button("create", ButtonKind::Primary, sizes)
                    .child("Create a note")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.notes = 1;
                        cx.notify();
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(10.))
            .child(card().p(px(12.)).child("Untitled note"))
            .child(
                link("remove", "Delete it", sizes).on_click(cx.listener(|this, _, _, cx| {
                    this.notes = 0;
                    cx.notify();
                })),
            )
    }
}
