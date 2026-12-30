use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, select};

#[derive(Default)]
pub struct Demo {
    hour: usize,
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let hours = (0..24).map(|hour| format!("{hour:02}:00"));
        let pick = cx.processor(|this: &mut Self, index, _, cx| {
            this.hour = index;
            cx.notify();
        });
        div().flex().child(
            select(
                "hour",
                hours,
                Some(self.hour),
                "Time",
                sizes,
                pick,
                window,
                cx,
            )
            .w(px(180.)),
        )
    }
}
