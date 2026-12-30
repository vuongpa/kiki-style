use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, Tone, alert};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(alert(Tone::Accent, sizes).child("A new version is ready to install."))
            .child(alert(Tone::Success, sizes).child("All checks passed."))
            .child(alert(Tone::Warning, sizes).child("The usage limit resets in one hour."))
            .child(alert(Tone::Danger, sizes).child("The host refused the connection."))
    }
}
