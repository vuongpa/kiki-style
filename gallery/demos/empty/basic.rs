use gpui::{Context, IntoElement, Render, Window};
use kiki_ui::{Sizes, empty};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        empty("No sessions yet", Sizes::default())
    }
}
