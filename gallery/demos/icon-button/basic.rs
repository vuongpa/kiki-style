use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{ButtonKind, Sizes, disabled, hsl, icon, icon_button, style};

#[derive(Default)]
pub struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        div()
            .flex()
            .gap(px(8.))
            .child(
                icon_button("add", ButtonKind::Primary, sizes).child(icon(
                    "plus",
                    14.,
                    hsl(style().on_accent),
                )),
            )
            .child(
                icon_button("copy", ButtonKind::Secondary, sizes).child(icon(
                    "copy",
                    14.,
                    hsl(style().body),
                )),
            )
            .child(
                icon_button("delete", ButtonKind::Danger, sizes).child(icon(
                    "trash",
                    14.,
                    hsl(style().danger),
                )),
            )
            .child(disabled(
                icon_button("off", ButtonKind::Secondary, sizes).child(icon(
                    "search",
                    14.,
                    hsl(style().body),
                )),
            ))
    }
}
