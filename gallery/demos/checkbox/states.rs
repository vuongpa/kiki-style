use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, checkbox, choice, disabled};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(choice("off", checkbox(false), "Unchecked", sizes))
            .child(choice("on", checkbox(true), "Checked", sizes))
            .child(disabled(choice("off-disabled", checkbox(false), "Disabled", sizes)))
            .child(disabled(choice("on-disabled", checkbox(true), "Disabled", sizes)))
    }
}
