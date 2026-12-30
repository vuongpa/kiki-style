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
    frame: Color(0xeef0f4),
    popup: Color(0xffffff),
    soft: Color(0xedf0f4),
    hover: Color(0xe4e8ef),
    selected: Color(0xdbe3ff),
    bubble: Color(0xf2f6ff),
    code: Color(0xf6f8fa),
    ink: Color(0x121418),
    body: Color(0x353a45),
    mute: Color(0x555d6d),
    line: Color(0xdde1e8),
    boxline: Color(0xb9c0cd),
    check: Color(0x8b94a6),
    accent: Color(0x3451d1),
    accent_hover: Color(0x2a42ad),
    on_accent: Color(0xffffff),
    link: Color(0x2f49bd),
    blue: Color(0x1c7ed6),
    green: Color(0x2f9e44),
    amber: Color(0xf08c00),
    purple: Color(0x7048e8),
    orange: Color(0xe8590d),
    red: Color(0xe03131),
    danger: Color(0xb42318),
    warn: Color(0xe67700),
    needs: Color(0xe8590d),
    done: Color(0xa2abb9),
    slate: Color(0x5c6b7a),
    plum: Color(0x9c36b5),
    add_ink: Color(0x2b8a3e),
    add_soft: Color(0xe6f4e8),
    del_soft: Color(0xfde8e6),
    warn_soft: Color(0xfff4d6),
    warn_ink: Color(0x7a5200),
    banner: Color(0xfdecea),
    banner_ink: Color(0x8a1c13),
    banner_line: Color(0xf1b4ae),
    danger_line: Color(0xe5a29c),
    toast: Color(0x121418),
    toast_error: Color(0xc92a2a),
    toast_ink: Color(0xffffff),
    toast_link: Color(0x91a7ff),
    toast_mute: Color(0xcfd4dc),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tint {
    pub surface: u32,
    pub raised: u32,
    pub bubble: u32,
    pub frame: u32,
    pub ink: u32,
    pub mute: u32,
    pub faint: u32,
    pub accent: u32,
    pub bright: u32,
    pub on_accent: u32,
    pub destructive: u32,
}

pub const DARK_TINT: Tint = Tint {
    surface: 0x1d1e22,
    raised: 0x27292f,
    bubble: 0x3a3d46,
    frame: 0x141518,
    ink: 0xf0f1f3,
    mute: 0xa7abb5,
    faint: 0x7a7e89,
    accent: 0x5b76f0,
    bright: 0x91a7ff,
    on_accent: 0xffffff,
    destructive: 0xc44a4a,
};

impl Tint {
    pub fn palette(&self) -> Palette {
        let surface = Color(self.surface);
        let ink = Color(self.ink);
        let mute = Color(self.mute);
        let raised = Color(self.raised);
        let bubble = Color(self.bubble);
        let blue = Color(0x5caaf6);
        let green = Color(0x35c264);
        let amber = Color(0xdb932e);
        let red = Color(0xf7796d);
        let destructive = Color(self.destructive);
        Palette {
            dark: true,
            surface,
            frame: Color(self.frame),
            popup: raised,
            soft: raised,
            hover: surface.step_toward(ink, 1.11),
            selected: surface.mix(Color(self.accent), 0.35),
            bubble,
            code: raised,
            ink,
            body: ink.mix(mute, 0.4),
            mute,
            line: surface.step_toward(ink, 1.2),
            boxline: surface.step_toward(ink, 1.5),
            check: mute,
            accent: Color(self.accent),
            accent_hover: Color(self.accent).mix(Color::WHITE, 0.14),
            on_accent: Color(self.on_accent),
            link: Color(self.bright),
            blue,
            green,
            amber,
            purple: Color(0xa890d5),
            orange: Color(0xf97316),
            red,
            danger: Color(0xd8847b),
            warn: amber,
            needs: amber,
            done: bubble,
            slate: Color(self.faint),
            plum: Color(0xb07ad0),
            add_ink: Color(0x6cb17b),
            add_soft: surface.mix(green, 0.16),
            del_soft: surface.mix(red, 0.16),
            warn_soft: surface.mix(amber, 0.18),
            warn_ink: Color(0xe0be6e),
            banner: surface.mix(red, 0.16),
            banner_ink: Color(0xd8847b),
            banner_line: surface.mix(red, 0.4),
            danger_line: surface.mix(destructive, 0.55),
            toast: bubble,
            toast_error: surface.mix(destructive, 0.55),
            toast_ink: ink,
            toast_link: Color(self.bright),
            toast_mute: mute,
        }
    }
}

pub fn dark() -> Palette {
    DARK_TINT.palette()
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
