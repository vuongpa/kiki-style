use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, deferred, div, px,
};
use kiki_ui::{ButtonKind, Sizes, button, hsl, icon, menu_item, menu_panel, style};

#[derive(Default)]
pub struct Demo {
    open: bool,
    last: &'static str,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let items = ["Duplicate", "Archive", "Export"].map(|label| {
            menu_item(label, false, sizes)
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open = false;
                    this.last = label;
                    cx.notify();
                }))
        });
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .relative()
                    .child(
                        button("actions", ButtonKind::Secondary, sizes)
                            .child("Actions")
                            .child(icon("chevron-down", 14., hsl(style().mute)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = !this.open;
                                cx.notify();
                            })),
                    )
                    .children(self.open.then(|| {
                        deferred(
                            menu_panel()
                                .id("actions-menu")
                                .occlude()
                                .absolute()
                                .top(px(30.))
                                .left_0()
                                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                    this.open = false;
                                    cx.notify();
                                }))
                                .children(items),
                        )
                    })),
            )
            .child(self.last)
    }
}
