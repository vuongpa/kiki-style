use crate::color::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub dark: bool,
    pub surface: Color,
    pub frame: Color,
    pub popup: Color,
    pub soft: Color,
    pub hover: Color,
    pub selected: Color,
    pub bubble: Color,
    pub code: Color,
    pub ink: Color,
    pub body: Color,
    pub mute: Color,
    pub line: Color,
    pub boxline: Color,
    pub check: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub on_accent: Color,
    pub link: Color,
    pub blue: Color,
    pub green: Color,
    pub amber: Color,
    pub purple: Color,
    pub orange: Color,
    pub red: Color,
    pub danger: Color,
    pub warn: Color,
    pub needs: Color,
    pub done: Color,
    pub slate: Color,
    pub plum: Color,
    pub add_ink: Color,
    pub add_soft: Color,
    pub del_soft: Color,
    pub warn_soft: Color,
    pub warn_ink: Color,
    pub banner: Color,
    pub banner_ink: Color,
    pub banner_line: Color,
    pub danger_line: Color,
    pub toast: Color,
    pub toast_error: Color,
    pub toast_ink: Color,
    pub toast_link: Color,
    pub toast_mute: Color,
}

pub const LIGHT: Palette = Palette {
    dark: false,
    surface: Color(0xffffff),
    frame: Color(0xf4f4f5),
    popup: Color(0xffffff),
    soft: Color(0xf0f0f1),
    hover: Color(0xe9e9eb),
    selected: Color(0xe2e2e5),
    bubble: Color(0xf4f4f5),
    code: Color(0xf7f7f8),
    ink: Color(0x141416),
    body: Color(0x141416),
    mute: Color(0x3f3f46),
    line: Color(0xdedee2),
    boxline: Color(0xc0c0c6),
    check: Color(0x6b6b73),
    accent: Color(0x1f1f23),
    accent_hover: Color(0x3c3c42),
    on_accent: Color(0xffffff),
    link: Color(0x1f1f23),
    blue: Color(0x1c7ed6),
    green: Color(0x2f9e44),
    amber: Color(0xf08c00),
    purple: Color(0x7048e8),
    orange: Color(0xe8590d),
    red: Color(0xe03131),
    danger: Color(0xc92a2a),
    warn: Color(0xe67700),
    needs: Color(0xe8590d),
    done: Color(0xa1a1aa),
    slate: Color(0x5c677d),
    plum: Color(0xae3ec9),
    add_ink: Color(0x2b8a3e),
    add_soft: Color(0xe6f6e9),
    del_soft: Color(0xfdeaea),
    warn_soft: Color(0xfff4d6),
    warn_ink: Color(0x7a5200),
    banner: Color(0xfdeaea),
    banner_ink: Color(0x8a1c13),
    banner_line: Color(0xf1b4ae),
    danger_line: Color(0xe5a29c),
    toast: Color(0x1f1f23),
    toast_error: Color(0xc92a2a),
    toast_ink: Color(0xffffff),
    toast_link: Color(0xffffff),
    toast_mute: Color(0xd4d4d8),
};

const DARK: Palette = Palette {
    dark: true,
    surface: Color(0x1d1e22),
    frame: Color(0x141518),
    popup: Color(0x25262b),
    soft: Color(0x27292f),
    hover: Color(0x2d2f36),
    selected: Color(0x35353b),
    bubble: Color(0x2a2a2f),
    code: Color(0x17181b),
    ink: Color(0xf0f1f3),
    body: Color(0xf0f1f3),
    mute: Color(0xe4e4e7),
    line: Color(0x33353c),
    boxline: Color(0x4a4d57),
    check: Color(0x9a9ea8),
    accent: Color(0xe4e4e7),
    accent_hover: Color(0xfafafa),
    on_accent: Color(0x18181b),
    link: Color(0xfafafa),
    blue: Color(0x4dabf7),
    green: Color(0x51cf66),
    amber: Color(0xffd43b),
    purple: Color(0x9775fa),
    orange: Color(0xff922b),
    red: Color(0xff6b6b),
    danger: Color(0xff8f85),
    warn: Color(0xffd43b),
    needs: Color(0xff922b),
    done: Color(0x52525b),
    slate: Color(0x98a2b8),
    plum: Color(0xda77f2),
    add_ink: Color(0x69db7c),
    add_soft: Color(0x1c3324),
    del_soft: Color(0x3a2224),
    warn_soft: Color(0x3a3018),
    warn_ink: Color(0xffd978),
    banner: Color(0x3a2224),
    banner_ink: Color(0xff8f85),
    banner_line: Color(0x6b3a3d),
    danger_line: Color(0x8a4a4d),
    toast: Color(0x1d2027),
    toast_error: Color(0x8a2f2f),
    toast_ink: Color(0xffffff),
    toast_link: Color(0xffffff),
    toast_mute: Color(0xd4d4d8),
};

pub fn dark() -> Palette {
    DARK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_palette_keeps_its_text_readable() {
        for theme in [LIGHT, dark()] {
            for ground in [theme.surface, theme.frame, theme.code, theme.popup] {
                assert!(theme.ink.contrast(ground) >= 7.0, "{theme:?}");
                assert!(theme.mute.contrast(ground) >= 4.0, "{theme:?}");
            }
            assert!(theme.ink.contrast(theme.selected) >= 4.5, "{theme:?}");
            assert!(theme.ink.contrast(theme.bubble) >= 4.5, "{theme:?}");
            assert!(theme.on_accent.contrast(theme.accent) >= 4.5, "{theme:?}");
            assert!(theme.hover != theme.surface, "{theme:?}");
        }
    }

    #[test]
    fn dark_frame_sits_darker_than_surface() {
        let theme = dark();
        assert!(theme.frame.luminance() < theme.surface.luminance());
    }

    #[test]
    fn light_frame_sits_away_from_white_content() {
        assert!(LIGHT.frame.luminance() < LIGHT.surface.luminance());
    }
}
