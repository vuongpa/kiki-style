use crate::color::Color;

pub mod radius {
    pub const BUTTON: f32 = 7.0;
    pub const CONTROL: f32 = 6.0;
    pub const ROW: f32 = 6.0;
    pub const INPUT: f32 = 7.0;
    pub const CHECKBOX: f32 = 4.0;
    pub const MENU: f32 = 8.0;
    pub const DIALOG: f32 = 12.0;
    pub const CARD: f32 = 12.0;
}

pub mod spacing {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 10.0;
    pub const XL: f32 = 12.0;
}

pub mod text {
    pub const UI: f32 = 14.0;
    pub const CONTENT: f32 = 13.0;
    pub const CODE: f32 = 12.0;
    pub const SECTION_LABEL: f32 = 11.0;
}

pub mod size {
    pub const CONTROL: f32 = 31.0;
    pub const CONTROL_COMPACT: f32 = 25.0;
    pub const ICON: f32 = 16.0;
    pub const CHECK: f32 = 18.0;
    pub const CHECK_BORDER: f32 = 1.5;
    pub const TAB_BAR: f32 = 3.0;
    pub const DIALOG_TOP: f32 = 72.0;
}

pub const SECTION_LABEL_TRACKING: f32 = 0.06;
pub const DISABLED_OPACITY: f32 = 0.45;
pub const ACCENT_BAR: f32 = 2.0;
pub const FOCUS_BORDER: f32 = 1.5;

const NEAR_BLACK_LUMINANCE: f32 = 0.03;

fn shade(accent: Color, amount: f32) -> Color {
    let toward = if accent.luminance() < NEAR_BLACK_LUMINANCE {
        Color::WHITE
    } else {
        Color::BLACK
    };
    accent.mix(toward, amount)
}

pub fn accent_hover(accent: Color) -> Color {
    shade(accent, 0.19)
}

pub fn accent_press(accent: Color) -> Color {
    shade(accent, 0.28)
}

pub fn accent_hover_dark(accent: Color) -> Color {
    accent.mix(Color::WHITE, 0.14)
}

pub fn danger_hover(soft: Color, danger: Color) -> Color {
    soft.mix(danger, 0.10)
}

pub fn danger_press(soft: Color, danger: Color) -> Color {
    soft.mix(danger, 0.18)
}

pub fn selected_hover(selected: Color, accent: Color) -> Color {
    selected.mix(accent, 0.14)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accent_states_get_darker_in_order() {
        let accent = Color(0x4263eb);
        let hover = accent_hover(accent);
        let press = accent_press(accent);
        assert!(hover.luminance() < accent.luminance());
        assert!(press.luminance() < hover.luminance());
    }

    #[test]
    fn near_black_accent_states_get_lighter_in_order() {
        let accent = Color(0x1f1f23);
        assert!(accent_hover(accent).luminance() > accent.luminance());
        assert!(accent_press(accent).luminance() > accent_hover(accent).luminance());
    }

    #[test]
    fn dark_accent_hover_lightens() {
        let accent = Color(0x3b6fcf);
        assert!(accent_hover_dark(accent).luminance() > accent.luminance());
    }

    #[test]
    fn danger_states_deepen() {
        let soft = Color(0xfbe9e9);
        let danger = Color(0xc92a2a);
        let hover = danger_hover(soft, danger);
        assert!(hover.luminance() < soft.luminance());
        assert!(danger_press(soft, danger).luminance() < hover.luminance());
    }

    #[test]
    fn selected_hover_stays_inside_the_accent_family() {
        let selected = Color(0xe0e7ff);
        let hovered = selected_hover(selected, Color(0x4263eb));
        assert!(hovered.luminance() < selected.luminance());
        assert!(hovered.contrast(Color(0x1a1c20)) >= 4.5);
    }
}
