use gpui::Div;
use gpui::ElementId;
use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::Stateful;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use kiki_style::rules;

use crate::icon::icon;
use crate::sizes::Sizes;
use crate::tokens::hsl;
use crate::tokens::style;
use crate::tokens::tones;

pub fn menu_panel() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(1.))
        .p(px(rules::spacing::XS))
        .min_w(px(160.))
        .rounded(px(rules::radius::MENU))
        .border_1()
        .border_color(hsl(style().line))
        .bg(hsl(tones().popup))
        .shadow_lg()
}

pub fn menu_item(id: impl Into<ElementId>, selected: bool, sizes: Sizes) -> Stateful<Div> {
    let current = style();
    let hover = if selected {
        rules::selected_hover(current.selected, current.accent)
    } else {
        current.hover
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(px(rules::spacing::XL))
        .h(px(26. * sizes.scale))
        .px(px(rules::spacing::MD))
        .rounded(px(rules::radius::ROW))
        .text_size(sizes.small)
        .text_color(hsl(current.ink))
        .whitespace_nowrap()
        .cursor_pointer()
        .when(selected, |el| el.bg(hsl(current.selected)))
        .hover(move |el| el.bg(hsl(hover)))
        .active(|el| el.bg(hsl(style().selected)))
        .when(selected, |el| {
            el.child(div().absolute().right(px(rules::spacing::MD)).child(icon(
                "check",
                12.,
                hsl(current.accent),
            )))
            .pr(px(28.))
        })
}
