use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{Sizes, choice, radio};

const MODES: [&str; 3] = ["Ask before edits", "Edit automatically", "Plan only"];

#[derive(Default)]
pub struct Demo {
    mode: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let rows = MODES.iter().enumerate().map(|(index, label)| {
            choice(*label, radio(index == self.mode), *label, sizes).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.mode = index;
                    cx.notify();
                },
            ))
        });
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(4.))
            .children(rows)
            .child(format!("Mode: {}", MODES[self.mode]))
    }
}
