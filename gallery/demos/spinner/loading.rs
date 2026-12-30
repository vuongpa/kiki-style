use std::time::Duration;

use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{ButtonKind, Sizes, button, disabled, hsl, spinner, style};

#[derive(Default)]
pub struct Demo {
    saving: bool,
}

impl Demo {
    fn save(&mut self, cx: &mut Context<Self>) {
        self.saving = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.saving = false;
                cx.notify();
            })
        })
        .detach();
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let save = button("save", ButtonKind::Primary, sizes);
        div().flex().child(if self.saving {
            disabled(save)
                .child(spinner(12., hsl(style().on_accent)))
                .child("Saving")
        } else {
            save.child("Save for two seconds")
                .on_click(cx.listener(|this, _, _, cx| this.save(cx)))
        })
        .gap(px(8.))
    }
}
