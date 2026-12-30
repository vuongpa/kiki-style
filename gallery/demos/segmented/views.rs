use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, card, segmented};

const FILES: [&str; 3] = ["lib.rs", "palette.rs", "rules.rs"];

#[derive(Default)]
pub struct Demo {
    grid: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let files = FILES.map(|name| card().p(px(10.)).child(name));
        let list = div().flex().gap(px(8.));
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12.))
            .child(segmented(
                "layout",
                ["List", "Row"],
                usize::from(self.grid),
                sizes,
                cx.processor(|this, index, _, cx| {
                    this.grid = index == 1;
                    cx.notify();
                }),
            ))
            .child(if self.grid {
                list.children(files)
            } else {
                list.flex_col().w(px(220.)).children(files)
            })
    }
}
