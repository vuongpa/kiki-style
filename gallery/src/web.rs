use std::borrow::Cow;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use gpui::AnyView;
use gpui::App;
use gpui::AppContext;
use gpui::AsyncApp;
use gpui::Context;
use gpui::InteractiveElement;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::TaskExt;
use gpui::Window;
use gpui::WindowOptions;
use gpui::div;
use gpui::px;
use kiki_ui::hsl;
use kiki_ui::style;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::DEMOS;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = kikiResize)]
    fn resize_frame(height: f32);
}

thread_local! {
    static APP: RefCell<Option<AsyncApp>> = const { RefCell::new(None) };
}

struct Stage {
    demo: Option<AnyView>,
    name: String,
    height: Rc<Cell<f32>>,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let height = self.height.clone();
        let stage = div()
            .on_children_prepainted(move |bounds, _, _| {
                let Some(content) = bounds.first() else {
                    return;
                };
                let next = f32::from(content.size.height);
                if height.replace(next) != next {
                    resize_frame(next);
                }
            })
            .id("stage")
            .size_full()
            .overflow_y_scroll()
            .p(px(20.))
            .text_size(px(kiki_ui::UI_TEXT))
            .bg(hsl(style().surface))
            .text_color(hsl(style().ink));
        match &self.demo {
            Some(demo) => stage.child(demo.clone()),
            None => stage.child(format!("Unknown demo: {}", self.name)),
        }
    }
}

fn apply_theme(dark: bool) {
    kiki_ui::set_theme(&if dark {
        kiki_style::dark()
    } else {
        kiki_style::LIGHT
    });
}

fn query(key: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search)
        .ok()?
        .get(key)
}

#[wasm_bindgen]
pub fn start(fonts: Vec<js_sys::Uint8Array>) {
    gpui_platform::web_init();
    let name = query("demo").unwrap_or_default();
    apply_theme(query("theme").as_deref() == Some("dark"));
    let fonts: Vec<Cow<'static, [u8]>> = fonts.iter().map(|font| font.to_vec().into()).collect();
    gpui_platform::single_threaded_web()
        .with_assets(kiki_ui::Assets)
        .run(move |cx: &mut App| {
            cx.text_system()
                .add_fonts(fonts)
                .expect("the bundled fonts load");
            kiki_ui::init(cx);
            APP.set(Some(cx.to_async()));
            let window = cx.open_window(WindowOptions::default(), |_, cx| {
                let demo = DEMOS
                    .iter()
                    .find(|(id, _)| *id == name)
                    .map(|(_, build)| build(cx));
                cx.new(|_| Stage {
                    demo,
                    name,
                    height: Rc::default(),
                })
            });
            window.detach_and_log_err(cx);
        });
}

#[wasm_bindgen(js_name = setDark)]
pub fn set_dark(dark: bool) {
    apply_theme(dark);
    APP.with_borrow(|app| {
        if let Some(app) = app {
            app.update(|cx| cx.refresh_windows());
        }
    });
}
