use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, disabled, tabs};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div().flex().flex_col().gap(px(12.)).child(disabled(tabs(
            "locked",
            ["Overview", "History"],
            0,
            sizes,
            |_, _, _| {},
        )))
    }
}
