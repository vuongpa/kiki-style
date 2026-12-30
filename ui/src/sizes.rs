use gpui::Pixels;
use gpui::px;
use kiki_style::rules::size;

pub const UI_TEXT: f32 = 14.0;
pub const CONTENT_TEXT: f32 = 13.0;
pub const CODE_TEXT: f32 = 12.0;

#[derive(Clone, Copy)]
pub struct Sizes {
    pub text: Pixels,
    pub small: Pixels,
    pub line: Pixels,
    pub row: Pixels,
    pub tool_row: Pixels,
    pub bar: Pixels,
    pub tabs: Pixels,
    pub control: Pixels,
    pub scale: f32,
    pub content: Pixels,
    pub content_line: Pixels,
    pub code: Pixels,
    pub code_line: Pixels,
    pub width: Option<Pixels>,
}

impl Sizes {
    pub fn new(text: f32, content: f32, code: f32, compact: bool, width: Option<f32>) -> Self {
        let small = if text <= 12.0 { text - 0.5 } else { text - 1.0 };
        let scale = text / UI_TEXT;
        let fit = |comfortable: f32, tight: f32| {
            px((if compact { tight } else { comfortable } * scale).round())
        };
        Self {
            text: px(text),
            small: px(small),
            line: px((text * 1.4_f32).round()),
            row: fit(30.0, 23.0),
            tool_row: fit(24.0, 20.0),
            bar: fit(40.0, 34.0),
            tabs: fit(size::CONTROL, 30.0),
            control: fit(size::CONTROL, size::CONTROL_COMPACT),
            scale,
            content: px(content),
            content_line: px((content * if compact { 1.4_f32 } else { 1.6 }).round()),
            code: px(code),
            code_line: px((code * 1.36_f32).round()),
            width: width.map(px),
        }
    }
}

impl Default for Sizes {
    fn default() -> Self {
        Self::new(UI_TEXT, CONTENT_TEXT, CODE_TEXT, false, None)
    }
}
