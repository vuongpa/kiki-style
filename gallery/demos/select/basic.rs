use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use kiki_ui::{Sizes, select};

const FRUITS: [&str; 4] = ["Mango", "Lychee", "Dragon fruit", "Longan"];

#[derive(Default)]
pub struct Demo {
    fruit: Option<usize>,
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Sizes::default();
        let pick = cx.processor(|this: &mut Self, index, _, cx| {
            this.fruit = Some(index);
            cx.notify();
        });
        let picked = match self.fruit {
            Some(index) => format!("You picked {}", FRUITS[index]),
            None => "Nothing picked yet".to_owned(),
        };
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(select(
                "fruit",
                FRUITS,
                self.fruit,
                "Pick a fruit",
                sizes,
                pick,
                window,
                cx,
            ))
            .child(picked)
    }
}
