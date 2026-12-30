use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{CODE_TEXT, CONTENT_TEXT, UI_TEXT, hsl, rules, style};

#[derive(Default)]
pub struct Demo;

fn sample(name: &str, size: f32, font: &str, text: &str) -> gpui::Div {
    div()
        .flex()
        .items_baseline()
        .gap(px(16.))
        .child(
            div()
                .w(px(120.))
                .flex_none()
                .text_size(px(12.))
                .text_color(hsl(style().mute))
                .child(format!("{name} {size}")),
        )
        .child(
            div()
                .font_family(font.to_owned())
                .text_size(px(size))
                .child(text.to_owned()),
        )
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ui = ".SystemUIFont";
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(sample("UI", UI_TEXT, ui, "Sidebar rows, tabs and buttons"))
            .child(sample("Content", CONTENT_TEXT, ui, "Timeline and table text"))
            .child(sample(
                "Code",
                CODE_TEXT,
                "Meslo Wide 105",
                "let hover = rules::accent_hover(accent);",
            ))
            .child(sample(
                "Section",
                rules::text::SECTION_LABEL,
                ui,
                "SECTION LABEL",
            ))
    }
}
