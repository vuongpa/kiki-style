use gpui::{
    App, Context, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use kiki_ui::{
    ButtonKind, InputState, Sizes, button, dialog, dialog_footer, dialog_panel, text_input,
};

#[derive(Default)]
pub struct Demo {
    open: bool,
    deleted: bool,
}

impl Demo {
    fn finish(&mut self, deleted: bool, cx: &mut Context<Self>) {
        self.open = false;
        self.deleted = deleted;
        cx.notify();
    }
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let entity = cx.entity();
        let close = move |_: &mut Window, cx: &mut App| {
            entity.update(cx, |this, cx| this.finish(false, cx));
        };
        let reason = window.use_keyed_state("reason", cx, |window, cx| {
            InputState::new(window, cx).placeholder("Reason (optional)")
        });
        let shown = self.open.then(|| {
            let cancel = close.clone();
            let panel = dialog_panel("Delete the branch?", sizes, close.clone())
                .child("This cannot be undone.")
                .child(text_input(&reason, false, sizes, window, cx))
                .child(
                    dialog_footer()
                        .child(
                            button("cancel", ButtonKind::Secondary, sizes)
                                .child("Cancel")
                                .on_click(move |_, window, cx| cancel(window, cx)),
                        )
                        .child(
                            button("delete", ButtonKind::Danger, sizes)
                                .child("Delete")
                                .on_click(cx.listener(|this, _, _, cx| this.finish(true, cx))),
                        ),
                );
            dialog("confirm", panel, close, window, cx)
        });
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                button("ask", ButtonKind::Danger, sizes)
                    .child("Delete branch")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = true;
                        this.deleted = false;
                        cx.notify();
                    })),
            )
            .child(if self.deleted {
                "The branch was deleted."
            } else {
                "The branch is safe."
            })
            .children(shown)
    }
}
