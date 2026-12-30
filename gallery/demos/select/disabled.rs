use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
use kiki_ui::{Sizes, disabled, select};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div().flex().child(disabled(select(
            "region",
            ["Singapore"],
            Some(0),
            "Region",
            sizes,
            |_, _, _| {},
            window,
            cx,
        )))
    }
}
