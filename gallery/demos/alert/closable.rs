use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div,
};
use kiki_ui::{ButtonKind, Sizes, Tone, alert, hsl, icon, icon_button, link, style};

#[derive(Default)]
pub struct Demo {
    closed: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        if self.closed {
            return div().child(link("again", "Show the alert again", sizes).on_click(
                cx.listener(|this, _, _, cx| {
                    this.closed = false;
                    cx.notify();
                }),
            ));
        }
        div().child(
            alert(Tone::Accent, sizes)
                .child(div().flex_1().child("Indexing runs in the background."))
                .child(
                    icon_button("dismiss", ButtonKind::Secondary, sizes)
                        .size(sizes.line)
                        .child(icon("close", 13., hsl(style().mute)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.closed = true;
                            cx.notify();
                        })),
                ),
        )
    }
}
