use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{InputState, Sizes, hsl, style, text_input};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let message = window.use_keyed_state("message", cx, |window, cx| {
            InputState::new(window, cx).placeholder("Gõ tiếng Việt vào đây")
        });
        let value = message.read(cx).value();
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w(px(320.))
            .child(text_input(&message, true, sizes, window, cx))
            .child(
                div()
                    .text_size(sizes.small)
                    .text_color(hsl(style().mute))
                    .child(format!("{} characters: {value}", value.chars().count())),
            )
    }
}
