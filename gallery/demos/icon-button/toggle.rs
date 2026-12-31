use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div,
    px,
};
use kiki_ui::{
    ButtonKind, IconStyle, Sizes, hsl, icon_button, style, styled_icon, toggle_on, tooltip,
};

#[derive(Default)]
pub struct Demo {
    on: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let weight = if self.on {
            IconStyle::Fill
        } else {
            IconStyle::Regular
        };
        let button = icon_button("search", ButtonKind::Secondary, sizes)
            .child(styled_icon(weight, "search", 18., hsl(style().ink)))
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
            .child(if self.on {
                "Search is on"
            } else {
                "Search is off"
            })
    }
}
