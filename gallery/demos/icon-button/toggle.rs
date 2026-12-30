use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{ButtonKind, Sizes, hsl, icon, icon_button, style, toggle_on, tooltip};

#[derive(Default)]
pub struct Demo {
    on: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let tint = if self.on { style().accent } else { style().body };
        let button = icon_button("search", ButtonKind::Secondary, sizes)
            .child(icon("search", 18., hsl(tint)))
            .tooltip(tooltip("Toggle search", sizes))
            .on_click(cx.listener(|this, _, _, cx| {
                this.on = !this.on;
                cx.notify();
            }));
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(if self.on { toggle_on(button) } else { button })
            .child(if self.on { "Search is on" } else { "Search is off" })
    }
}
