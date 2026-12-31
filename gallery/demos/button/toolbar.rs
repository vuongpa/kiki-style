use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div,
    px,
};
use kiki_ui::{
    IconStyle, Sizes, divider_vertical, hsl, style, styled_icon, toggle_on, tool, tooltip,
};

const TOOLS: [(&str, &str); 3] = [("search", "Search"), ("copy", "Copy"), ("trash", "Delete")];

#[derive(Default)]
pub struct Demo {
    active: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let tools = TOOLS.iter().enumerate().map(|(index, (name, label))| {
            let weight = if index == self.active {
                IconStyle::Fill
            } else {
                IconStyle::Regular
            };
            let button = tool(*name)
                .child(styled_icon(weight, name, 18., hsl(style().ink)))
                .tooltip(tooltip(*label, sizes))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.active = index;
                    cx.notify();
                }));
            if index == self.active {
                toggle_on(button)
            } else {
                button
            }
        });
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .children(tools)
            .child(divider_vertical())
            .child(format!("{} is active", TOOLS[self.active].1))
    }
}
