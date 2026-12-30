use gpui::{
    App, Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window,
    div,
};
use kiki_ui::{ButtonKind, Sizes, button, dialog, dialog_footer, dialog_panel};

#[derive(Default)]
pub struct Demo {
    open: bool,
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let entity = cx.entity();
        let close = move |_: &mut Window, cx: &mut App| {
            entity.update(cx, |this, cx| {
                this.open = false;
                cx.notify();
            });
        };
        let shown = self.open.then(|| {
            let done = close.clone();
            let panel = dialog_panel("About this workspace", sizes, close.clone())
                .child("Press Escape, click outside, or use a button to close.")
                .child(
                    dialog_footer().child(
                        button("done", ButtonKind::Primary, sizes)
                            .child("Done")
                            .on_click(move |_, window, cx| done(window, cx)),
                    ),
                );
            dialog("about", panel, close, window, cx)
        });
        div()
            .flex()
            .child(
                button("open", ButtonKind::Primary, sizes)
                    .child("Open dialog")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })),
            )
            .children(shown)
    }
}
