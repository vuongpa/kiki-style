use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, px};
use kiki_ui::{card, ellipsis, hsl, style};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        card()
            .w(px(240.))
            .p(px(12.))
            .gap(px(4.))
            .child(ellipsis().child("A very long session title that cannot fit on one line"))
            .child(
                ellipsis()
                    .text_color(hsl(style().mute))
                    .child("Tiêu đề tiếng Việt dài cũng được cắt gọn bằng dấu ba chấm"),
            )
    }
}
