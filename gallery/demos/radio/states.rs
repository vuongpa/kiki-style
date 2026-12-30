use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, choice, disabled, radio};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(choice("off", radio(false), "Not selected", sizes))
            .child(choice("on", radio(true), "Selected", sizes))
            .child(disabled(choice("off-disabled", radio(false), "Disabled", sizes)))
            .child(disabled(choice("on-disabled", radio(true), "Disabled", sizes)))
    }
}
