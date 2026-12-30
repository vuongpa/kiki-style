use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{disabled, switch};

#[derive(Default)]
pub struct Demo {
    on: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                switch("live", self.on).on_click(cx.listener(|this, _, _, cx| {
                    this.on = !this.on;
                    cx.notify();
                })),
            )
            .child(if self.on { "On" } else { "Off" })
            .child(disabled(switch("off-disabled", false)))
            .child(disabled(switch("on-disabled", true)))
    }
}
