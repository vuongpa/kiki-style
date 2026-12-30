use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{ButtonKind, Sizes, Tone, button, progress};

#[derive(Default)]
pub struct Demo {
    step: u8,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let tone = if self.step == 10 {
            Tone::Success
        } else {
            Tone::Accent
        };
        let step = |id: &'static str, label: &'static str, change: i8| {
            button(id, ButtonKind::Secondary, sizes)
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.step = this.step.saturating_add_signed(change).min(10);
                    cx.notify();
                }))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(progress(f32::from(self.step) / 10., tone))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(step("less", "Back", -1))
                    .child(step("more", "Next", 1))
                    .child(format!("{}%", self.step * 10)),
            )
    }
}
