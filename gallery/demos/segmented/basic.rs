use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, disabled, segmented};

#[derive(Default)]
pub struct Demo {
    selected: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12.))
            .child(segmented(
                "range",
                ["Day", "Week", "Month"],
                self.selected,
                sizes,
                cx.processor(|this, index, _, cx| {
                    this.selected = index;
                    cx.notify();
                }),
            ))
            .child(disabled(segmented(
                "locked",
                ["Day", "Week", "Month"],
                1,
                sizes,
                |_, _, _| {},
            )))
    }
}
