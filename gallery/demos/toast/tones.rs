use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, Tone, toast, toast_action};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(10.))
            .child(toast(Tone::Accent, "Copied to the clipboard", sizes))
            .child(toast(Tone::Success, "Branch pushed", sizes))
            .child(
                toast(Tone::Neutral, "Session archived", sizes)
                    .child(toast_action("undo", "Undo", sizes)),
            )
            .child(toast(Tone::Danger, "Could not reach the host", sizes))
    }
}
