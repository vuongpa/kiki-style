use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, tabs};

const TABS: [&str; 3] = ["Changes", "Files", "Terminal"];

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
            .gap(px(12.))
            .child(tabs(
                "panels",
                TABS,
                self.selected,
                sizes,
                cx.processor(|this, index, _, cx| {
                    this.selected = index;
                    cx.notify();
                }),
            ))
            .child(format!("The {} panel", TABS[self.selected]))
    }
}
