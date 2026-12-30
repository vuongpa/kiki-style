mod assets;
mod button;
mod choice;
mod display;
mod feedback;
mod fit;
mod icon;
mod input;
mod layout;
mod menu;
mod navigation;
mod select;
mod shortcut;
mod sizes;
mod tokens;

pub use gpui_base::input::InputEvent;
pub use gpui_base::input::InputState;
pub use kiki_style::rules;

pub use assets::{Assets, icon_names};
pub use button::{ButtonKind, button, disabled, icon_button, link, pill, toggle_on, tool};
pub use choice::{checkbox, choice, radio, switch};
pub use display::{card, dot, ellipsis, section_label};
pub use feedback::spinner;
pub use fit::Fit;
pub use icon::{icon, icon_prefix, set_icon_prefix, svg_icon};
pub use input::{field_box, input_box, input_slot, text_input};
pub use layout::{divider, divider_vertical};
pub use menu::{menu_item, menu_panel};
pub use navigation::{segmented, tabs};
pub use select::select;
pub use shortcut::{action_shortcut, primary_shortcut, shortcut_text};
pub use sizes::{CODE_TEXT, CONTENT_TEXT, Sizes, UI_TEXT};
pub use tokens::{Style, Tone, Tones, hsl, set_style, set_theme, set_tones, style, tones};

pub fn init(cx: &mut gpui::App) {
    gpui_base::init(cx);
}
