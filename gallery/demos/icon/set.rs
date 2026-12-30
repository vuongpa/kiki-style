use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{hsl, icon, icon_names, style};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(icon_names().map(|name| {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.))
                    .w(px(104.))
                    .py(px(10.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(hsl(style().line))
                    .child(icon(name, 20., hsl(style().ink)))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(hsl(style().mute))
                            .child(name),
                    )
            }))
    }
}
