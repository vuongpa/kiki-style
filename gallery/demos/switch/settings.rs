use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{card, divider, switch};

const SETTINGS: [&str; 3] = ["Desktop notifications", "Sound on finish", "Compact rows"];

pub struct Demo {
    on: [bool; 3],
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            on: [true, false, false],
        }
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = SETTINGS.iter().enumerate().flat_map(|(index, label)| {
            let row = div()
                .flex()
                .items_center()
                .justify_between()
                .py(px(10.))
                .child(*label)
                .child(switch(*label, self.on[index]).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.on[index] = !this.on[index];
                        cx.notify();
                    },
                )));
            [(index > 0).then(divider), Some(row)].into_iter().flatten()
        });
        card().w(px(320.)).px(px(14.)).py(px(4.)).children(rows)
    }
}
