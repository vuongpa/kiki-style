use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{Sizes, checkbox, choice, divider};

const CHECKS: [&str; 3] = ["Format", "Lint", "Test"];

#[derive(Default)]
pub struct Demo {
    chosen: [bool; 3],
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let every = self.chosen.iter().all(|on| *on);
        let rows = CHECKS.iter().enumerate().map(|(index, label)| {
            choice(*label, checkbox(self.chosen[index]), *label, sizes).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.chosen[index] = !this.chosen[index];
                    cx.notify();
                },
            ))
        });
        let count = self.chosen.iter().filter(|on| **on).count();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(4.))
            .child(
                choice("all", checkbox(every), "Run everything", sizes).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.chosen = [!every; 3];
                        cx.notify();
                    },
                )),
            )
            .child(divider())
            .children(rows)
            .child(format!("{count} of 3 selected"))
    }
}
