use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{hsl, rules::radius, style};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let radii = [
            ("CHECKBOX", radius::CHECKBOX),
            ("CONTROL", radius::CONTROL),
            ("INPUT", radius::INPUT),
            ("BUTTON", radius::BUTTON),
            ("MENU", radius::MENU),
            ("DIALOG", radius::DIALOG),
            ("CARD", radius::CARD),
        ];
        div()
            .flex()
            .flex_wrap()
            .gap(px(14.))
            .children(radii.map(|(name, value)| {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(11.))
                    .child(
                        div()
                            .size(px(56.))
                            .rounded(px(value))
                            .border_1()
                            .border_color(hsl(style().accent))
                            .bg(hsl(style().selected)),
                    )
                    .child(format!("{name} {value}"))
            }))
    }
}
