#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub u32);

impl Color {
    pub const BLACK: Self = Self(0x000000);
    pub const WHITE: Self = Self(0xffffff);

    pub fn hex(self) -> String {
        format!("#{:06x}", self.0)
    }

    pub fn channels(self) -> [f32; 3] {
        [16, 8, 0].map(|shift| ((self.0 >> shift) & 0xff) as f32 / 255.0)
    }

    pub fn from_channels(channels: [f32; 3]) -> Self {
        let [r, g, b] =
            channels.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round().max(0.0) as u32);
        Self(r << 16 | g << 8 | b)
    }

    pub fn linear(self) -> [f32; 3] {
        self.channels().map(|c| match c <= 0.040_45 {
            true => c / 12.92,
            false => ((c + 0.055) / 1.055).powf(2.4),
        })
    }

    pub fn from_linear(linear: [f32; 3]) -> Self {
        Self::from_channels(linear.map(|c| match c <= 0.003_130_8 {
            true => c * 12.92,
            false => 1.055 * c.powf(1.0 / 2.4) - 0.055,
        }))
    }

    pub fn luminance(self) -> f32 {
        let [r, g, b] = self.linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    pub fn contrast(self, other: Self) -> f32 {
        let (a, b) = (self.luminance() + 0.05, other.luminance() + 0.05);
        a.max(b) / a.min(b)
    }

    pub fn mix(self, other: Self, amount: f32) -> Self {
        let (from, to) = (self.channels(), other.channels());
        Self::from_channels(std::array::from_fn(|i| {
            from[i] + (to[i] - from[i]) * amount
        }))
    }

    pub fn step_toward(self, other: Self, ratio: f32) -> Self {
        let (from, to) = (self.linear(), other.linear());
        let span = other.luminance() - self.luminance();
        if span <= 0.0 {
            return self;
        }
        let wanted = ratio * (self.luminance() + 0.05) - 0.05;
        let amount = ((wanted - self.luminance()) / span).clamp(0.0, 1.0);
        Self::from_linear(std::array::from_fn(|i| {
            from[i] + (to[i] - from[i]) * amount
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_endpoints_and_midpoint() {
        let black = Color::BLACK;
        let white = Color::WHITE;
        assert_eq!(black.mix(white, 0.0), black);
        assert_eq!(black.mix(white, 1.0), white);
        assert_eq!(black.mix(white, 0.5), Color(0x808080));
    }

    #[test]
    fn contrast_is_symmetric_and_ordered() {
        let ink = Color(0x1a1c20);
        let white = Color::WHITE;
        let body = Color(0x3c414c);
        assert!((ink.contrast(white) - white.contrast(ink)).abs() < 0.01);
        assert!(ink.contrast(white) > ink.contrast(body));
    }

    #[test]
    fn step_toward_reaches_the_target_ratio() {
        let surface = Color(0x1f1f22);
        let ink = Color(0xfafafa);
        let hovered = surface.step_toward(ink, 1.11);
        assert!(hovered.luminance() > surface.luminance());
        let wanted = 1.11 * (surface.luminance() + 0.05) - 0.05;
        assert!((hovered.luminance() - wanted).abs() < 0.02);
        assert_eq!(surface.step_toward(surface, 1.11), surface);
    }
}
