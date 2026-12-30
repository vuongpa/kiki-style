use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{InputState, Sizes, hsl, icon, style, text_input};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let search = window.use_keyed_state("search", cx, |window, cx| {
            InputState::new(window, cx)
                .placeholder("Search files")
                .default_value("palette.rs")
        });
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .w(px(300.))
            .child(icon("search", 18., hsl(style().mute)))
            .child(text_input(&search, true, sizes, window, cx))
    }
}
