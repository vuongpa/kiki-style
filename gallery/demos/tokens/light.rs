use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_style::{Color, LIGHT, Palette};
use kiki_ui::{hsl, style};

#[derive(Default)]
pub struct Demo;

fn tokens(palette: Palette) -> [(&'static str, Color); 24] {
    [
        ("surface", palette.surface),
        ("frame", palette.frame),
        ("popup", palette.popup),
        ("soft", palette.soft),
        ("hover", palette.hover),
        ("selected", palette.selected),
        ("bubble", palette.bubble),
        ("code", palette.code),
        ("ink", palette.ink),
        ("body", palette.body),
        ("mute", palette.mute),
        ("line", palette.line),
        ("boxline", palette.boxline),
        ("check", palette.check),
        ("accent", palette.accent),
        ("accent_hover", palette.accent_hover),
        ("on_accent", palette.on_accent),
        ("link", palette.link),
        ("green", palette.green),
        ("warn", palette.warn),
        ("danger", palette.danger),
        ("add_soft", palette.add_soft),
        ("warn_soft", palette.warn_soft),
        ("del_soft", palette.del_soft),
    ]
}

fn swatch((name, color): (&'static str, Color)) -> Div {
    div()
        .flex()
        .flex_col()
        .w(px(108.))
        .rounded(px(8.))
        .border_1()
        .border_color(hsl(style().line))
        .overflow_hidden()
        .child(div().h(px(40.)).bg(hsl(color)))
        .child(
            div()
                .flex()
                .flex_col()
                .px(px(8.))
                .py(px(4.))
                .text_size(px(11.))
                .child(name)
                .child(
                    div()
                        .font_family("Meslo Wide 105")
                        .text_color(hsl(style().mute))
                        .child(format!("#{:06x}", color.0)),
                ),
        )
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(tokens(LIGHT).map(swatch))
    }
}
