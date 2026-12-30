use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{IconStyle, Sizes, hsl, icon_names, segmented, style, styled_icon};

const STYLES: [(&str, IconStyle); 4] = [
    ("Regular", IconStyle::Regular),
    ("Bold", IconStyle::Bold),
    ("Fill", IconStyle::Fill),
    ("Duotone", IconStyle::Duotone),
];

#[derive(Default)]
pub struct Demo {
    picked: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (_, chosen) = STYLES[self.picked];
        let view = cx.entity();
        let picker = segmented(
            "icon-style",
            STYLES.map(|(label, _)| label),
            self.picked,
            Sizes::default(),
            move |index, _, cx| {
                view.update(cx, |demo, cx| {
                    demo.picked = index;
                    cx.notify();
                })
            },
        );
        let grid = div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(icon_names().map(|name| {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.))
                    .w(px(136.))
                    .py(px(12.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(hsl(style().line))
                    .child(styled_icon(chosen, name, 24., hsl(style().ink)))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(hsl(style().mute))
                            .child(name),
                    )
            }));
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(div().flex().child(picker))
            .child(grid)
    }
}
