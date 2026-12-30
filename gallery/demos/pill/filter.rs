use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{Sizes, pill, toggle_on};

const FILTERS: [&str; 4] = ["Open", "Running", "Waiting", "Done"];

#[derive(Default)]
pub struct Demo {
    chosen: [bool; 4],
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let pills = FILTERS.iter().enumerate().map(|(index, label)| {
            let button = pill(*label, *label, sizes).on_click(cx.listener(move |this, _, _, cx| {
                this.chosen[index] = !this.chosen[index];
                cx.notify();
            }));
            if self.chosen[index] {
                toggle_on(button)
            } else {
                button
            }
        });
        let count = self.chosen.iter().filter(|on| **on).count();
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(div().flex().flex_wrap().gap(px(8.)).children(pills))
            .child(format!("{count} filters applied"))
    }
}
