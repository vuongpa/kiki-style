use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, divider, kbd, primary_shortcut};

fn keys(mac: &'static str, other: &'static str) -> String {
    primary_shortcut(mac, other).unwrap_or_default().to_string()
}

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let row = |label: &'static str, keys: String| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(label)
                .child(kbd(keys, sizes))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w(px(260.))
            .child(row("Command palette", keys("cmd-k", "ctrl-k")))
            .child(divider())
            .child(row("Save", keys("cmd-s", "ctrl-s")))
            .child(divider())
            .child(row("New tab", keys("cmd-t", "ctrl-t")))
    }
}
