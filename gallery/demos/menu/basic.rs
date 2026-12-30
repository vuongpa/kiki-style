use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use kiki_ui::{Sizes, disabled, divider, hsl, kbd, menu_item, menu_panel, style};

#[derive(Default)]
pub struct Demo {
    sort: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let sorts = ["Name", "Last used", "Size"]
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                menu_item(label, index == self.sort, sizes)
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.sort = index;
                        cx.notify();
                    }))
            });
        div().flex().items_start().gap(px(16.)).child(
            menu_panel()
                .w(px(220.))
                .children(sorts)
                .child(divider())
                .child(
                    menu_item("rename", false, sizes)
                        .child("Rename")
                        .child(kbd("F2", sizes)),
                )
                .child(disabled(
                    menu_item("remove", false, sizes)
                        .child(div().text_color(hsl(style().danger)).child("Remove")),
                )),
        )
    }
}
