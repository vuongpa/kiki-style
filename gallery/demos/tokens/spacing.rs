use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{hsl, rules::spacing, style};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let steps = [
            ("XS", spacing::XS),
            ("SM", spacing::SM),
            ("MD", spacing::MD),
            ("LG", spacing::LG),
            ("XL", spacing::XL),
        ];
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(steps.map(|(name, value)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .text_size(px(12.))
                    .child(div().w(px(56.)).child(format!("{name} {value}")))
                    .child(div().h(px(12.)).w(px(value * 8.)).bg(hsl(style().accent)))
            }))
    }
}
