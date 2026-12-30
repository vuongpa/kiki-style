use std::cell::Cell;
use std::rc::Rc;

use gpui::App;
use gpui::Bounds;
use gpui::Context;
use gpui::Div;
use gpui::ElementId;
use gpui::FocusHandle;
use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::Pixels;
use gpui::SharedString;
use gpui::Stateful;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::Window;
use gpui::anchored;
use gpui::deferred;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use gpui_base::ElementExt;
use kiki_style::rules;

use crate::display::ellipsis;
use crate::icon::icon;
use crate::menu::menu_item;
use crate::menu::menu_panel;
use crate::sizes::Sizes;
use crate::tokens::hsl;
use crate::tokens::style;

struct SelectState {
    open: bool,
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    trigger: Rc<Cell<Bounds<Pixels>>>,
}

impl SelectState {
    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = true;
        self.previous = window.focused(cx);
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        if let Some(previous) = self.previous.take() {
            window.focus(&previous, cx);
        }
        cx.notify();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn select<T: Into<SharedString>>(
    id: impl Into<ElementId>,
    options: impl IntoIterator<Item = T>,
    selected: Option<usize>,
    placeholder: impl Into<SharedString>,
    sizes: Sizes,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id: ElementId = id.into();
    let state = window.use_keyed_state(id.clone(), cx, |_, cx| SelectState {
        open: false,
        focus: cx.focus_handle(),
        previous: None,
        trigger: Rc::default(),
    });
    let (open, focus, trigger) = {
        let current = state.read(cx);
        (current.open, current.focus.clone(), current.trigger.clone())
    };
    let options: Vec<SharedString> = options.into_iter().map(Into::into).collect();
    let chosen = selected.and_then(|index| options.get(index).cloned());
    let empty = chosen.is_none();
    let current = style();
    let on_select = Rc::new(on_select);
    let toggle = state.clone();
    let measured = trigger.clone();
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(rules::spacing::MD))
        .h(sizes.control)
        .min_w(px(190.))
        .pl(px(10.))
        .pr(px(rules::spacing::LG))
        .rounded(px(rules::radius::INPUT))
        .border_1()
        .border_color(hsl(if open {
            current.accent
        } else {
            current.boxline
        }))
        .bg(hsl(current.surface))
        .text_size(sizes.text)
        .text_color(hsl(if empty { current.mute } else { current.ink }))
        .cursor_pointer()
        .hover(|el| el.bg(hsl(style().hover)))
        .active(|el| el.bg(hsl(style().selected)))
        .on_prepaint(move |bounds, _, _| measured.set(bounds))
        .on_click(move |_, window, cx| {
            toggle.update(cx, |state, cx| {
                if state.open {
                    state.close(window, cx);
                } else {
                    state.open(window, cx);
                }
            });
        })
        .child(
            ellipsis()
                .flex_1()
                .child(chosen.unwrap_or(placeholder.into())),
        )
        .child(icon("chevron-down", 16., hsl(current.mute)))
        .when(open, |this| {
            let width = trigger.get().size.width;
            let outside = state.clone();
            let escape = state.clone();
            let picked = state.clone();
            let items = options.into_iter().enumerate().map(move |(index, label)| {
                let on_select = on_select.clone();
                let picked = picked.clone();
                menu_item(("kiki-option", index), selected == Some(index), sizes)
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        picked.update(cx, |state, cx| state.close(window, cx));
                        on_select(index, window, cx);
                    })
                    .child(label)
            });
            this.child(
                div().absolute().left_0().bottom_0().child(deferred(
                    anchored().snap_to_window_with_margin(px(8.)).child(
                        menu_panel()
                            .id("kiki-options")
                            .occlude()
                            .track_focus(&focus)
                            .mt(px(rules::spacing::XS))
                            .w(width)
                            .max_h(px(260.))
                            .overflow_y_scroll()
                            .on_mouse_down_out(move |event, window, cx| {
                                if !trigger.get().contains(&event.position) {
                                    outside.update(cx, |state, cx| state.close(window, cx));
                                }
                            })
                            .on_key_down(move |event, window, cx| {
                                if event.keystroke.key == "escape" {
                                    cx.stop_propagation();
                                    escape.update(cx, |state, cx| state.close(window, cx));
                                }
                            })
                            .children(items),
                    ),
                )),
            )
        })
}
