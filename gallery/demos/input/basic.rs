use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{InputState, Sizes, text_input};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let name = window.use_keyed_state("name", cx, |window, cx| {
            InputState::new(window, cx).placeholder("Workspace name")
        });
        let locked = window.use_keyed_state("locked", cx, |window, cx| {
            let mut input = InputState::new(window, cx).default_value("Read from the config");
            input.set_disabled(true, cx);
            input
        });
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w(px(280.))
            .child(text_input(&name, false, sizes, window, cx))
            .child(text_input(&locked, false, sizes, window, cx))
    }
}
