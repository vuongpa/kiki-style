use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use kiki_ui::{Sizes, Tone, hsl, icon, link, tag};

const DEFAULT: [&str; 4] = ["rust", "gpui", "wasm", "design"];

pub struct Demo {
    tags: Vec<&'static str>,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            tags: DEFAULT.to_vec(),
        }
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let tags = self.tags.iter().copied().map(|name| {
            tag(name, Tone::Accent, sizes).child(
                div()
                    .id(name)
                    .rounded(px(3.))
                    .cursor_pointer()
                    .hover(|el| el.bg(hsl(Tone::Accent.ink()).opacity(0.16)))
                    .active(|el| el.bg(hsl(Tone::Accent.ink()).opacity(0.28)))
                    .child(icon("close", 16., hsl(Tone::Accent.ink())))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tags.retain(|tag| *tag != name);
                        cx.notify();
                    })),
            )
        });
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .children(tags)
            .child(
                link("restore", "Restore all", sizes).on_click(cx.listener(|this, _, _, cx| {
                    this.tags = DEFAULT.to_vec();
                    cx.notify();
                })),
            )
    }
}
