use std::rc::Rc;

use gpui::AnyElement;
use gpui::AnyView;
use gpui::App;
use gpui::AppContext;
use gpui::Context;
use gpui::Div;
use gpui::ElementId;
use gpui::FontWeight;
use gpui::InteractiveElement;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::Stateful;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::Window;
use gpui::anchored;
use gpui::deferred;
use gpui::div;
use gpui::hsla;
use gpui::point;
use gpui::px;
use kiki_style::rules;
use kiki_style::rules::size;

use crate::button::ButtonKind;
use crate::button::icon_button;
use crate::icon::icon;
use crate::sizes::Sizes;
use crate::tokens::hsl;
use crate::tokens::style;
use crate::tokens::tones;

struct Tooltip {
    text: SharedString,
    sizes: Sizes,
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let current = tones();
        div()
            .pt(px(rules::spacing::SM))
            .pl(px(rules::spacing::SM))
            .child(
                div()
                    .max_w(px(260.))
                    .px(px(rules::spacing::MD))
                    .py(px(rules::spacing::XS))
                    .rounded(px(rules::radius::CONTROL))
                    .bg(hsl(current.toast))
                    .text_color(hsl(current.toast_ink))
                    .text_size(self.sizes.small)
                    .line_height(self.sizes.line)
                    .shadow_md()
                    .child(self.text.clone()),
            )
    }
}

pub fn tooltip(
    text: impl Into<SharedString>,
    sizes: Sizes,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| {
        let text = text.clone();
        cx.new(|_| Tooltip { text, sizes }).into()
    }
}

pub fn dialog(
    id: impl Into<ElementId>,
    panel: impl IntoElement,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id: ElementId = id.into();
    let focus = window
        .use_keyed_state(id.clone(), cx, |window, cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            focus
        })
        .read(cx)
        .clone();
    let viewport = window.viewport_size();
    let on_close = Rc::new(on_close);
    let escape = on_close.clone();
    deferred(
        anchored().position(point(px(0.), px(0.))).child(
            div()
                .id(id)
                .occlude()
                .track_focus(&focus)
                .flex()
                .items_start()
                .justify_center()
                .w(viewport.width)
                .h(viewport.height)
                .p(px(rules::spacing::XL))
                .pt((viewport.height * 0.1).min(px(rules::size::DIALOG_TOP)))
                .bg(hsla(0., 0., 0., 0.4))
                .on_click(move |_, window, cx| on_close(window, cx))
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        escape(window, cx);
                    }
                })
                .child(panel),
        ),
    )
    .with_priority(1)
    .into_any_element()
}

pub fn dialog_panel(
    title: impl Into<SharedString>,
    sizes: Sizes,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id("kiki-dialog-panel")
        .occlude()
        .flex()
        .flex_col()
        .gap(px(13.))
        .w(px(420.))
        .max_w_full()
        .max_h_full()
        .overflow_y_scroll()
        .p(px(18.))
        .rounded(px(rules::radius::DIALOG))
        .border_1()
        .border_color(hsl(style().line))
        .bg(hsl(tones().popup))
        .shadow_lg()
        .text_size(sizes.text)
        .line_height(sizes.line)
        .text_color(hsl(style().ink))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(rules::spacing::MD))
                .child(
                    div()
                        .text_size(sizes.text + px(1.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title.into()),
                )
                .child(
                    icon_button("kiki-dialog-close", ButtonKind::Secondary, sizes)
                        .child(icon("close", size::ICON, hsl(style().ink)))
                        .on_click(move |_, window, cx| on_close(window, cx)),
                ),
        )
}

pub fn dialog_footer() -> Div {
    div()
        .flex()
        .flex_none()
        .justify_end()
        .gap(px(rules::spacing::LG))
}
