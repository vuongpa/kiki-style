#![allow(non_snake_case)]

mod registry {
    use gpui::AnyView;
    use gpui::App;
    use gpui::AppContext;

    include!(concat!(env!("OUT_DIR"), "/registry.rs"));
}

pub use registry::DEMOS;

#[cfg(target_family = "wasm")]
mod web;
