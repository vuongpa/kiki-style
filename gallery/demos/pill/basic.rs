use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, disabled, pill};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .gap(px(8.))
            .child(pill("branch", "main", sizes))
            .child(pill("model", "Automatic", sizes))
            .child(disabled(pill("locked", "Locked", sizes)))
    }
}
