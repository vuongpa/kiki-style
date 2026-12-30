use gpui::{Context, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div};
use kiki_ui::{Sizes, Tone, alert, hsl, style};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        alert(Tone::Warning, sizes).child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Unsaved changes"),
                )
                .child(
                    div()
                        .text_color(hsl(style().body))
                        .child("Closing this tab discards two edited files."),
                ),
        )
    }
}
