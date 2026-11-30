use gpui::{App, Global, Hsla, Styled, WindowAppearance, hsla};

#[cfg(target_os = "macos")]
pub const FONT_MONO: &str = "Menlo";
#[cfg(target_os = "windows")]
pub const FONT_MONO: &str = "Consolas";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const FONT_MONO: &str = "monospace";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub mode: Mode,
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub popover: Hsla,
    pub popover_foreground: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub destructive: Hsla,
    pub destructive_foreground: Hsla,
    pub border: Hsla,
    pub input: Hsla,
    pub ring: Hsla,
    pub chart: [Hsla; 5],
}

impl Global for Theme {}

impl Theme {
    pub fn dark() -> Self {
        Self {
            mode: Mode::Dark,
            background: hsla(240. / 360., 0.06, 0.09, 1.0),
            foreground: hsla(0., 0., 0.95, 1.0),
            card: hsla(240. / 360., 0.06, 0.12, 1.0),
            card_foreground: hsla(0., 0., 0.95, 1.0),
            popover: hsla(240. / 360., 0.06, 0.13, 1.0),
            popover_foreground: hsla(0., 0., 0.95, 1.0),
            primary: hsla(212. / 360., 0.92, 0.60, 1.0),
            primary_foreground: hsla(0., 0., 1.0, 1.0),
            secondary: hsla(240. / 360., 0.05, 0.18, 1.0),
            secondary_foreground: hsla(0., 0., 0.92, 1.0),
            muted: hsla(240. / 360., 0.05, 0.15, 1.0),
            muted_foreground: hsla(240. / 360., 0.05, 0.62, 1.0),
            accent: hsla(240. / 360., 0.05, 0.20, 1.0),
            accent_foreground: hsla(0., 0., 0.96, 1.0),
            destructive: hsla(0., 0.72, 0.56, 1.0),
            destructive_foreground: hsla(0., 0., 1.0, 1.0),
            border: hsla(240. / 360., 0.05, 0.22, 1.0),
            input: hsla(240. / 360., 0.05, 0.22, 1.0),
            ring: hsla(212. / 360., 0.92, 0.60, 1.0),
            chart: [
                hsla(212. / 360., 0.92, 0.60, 1.0),
                hsla(160. / 360., 0.70, 0.48, 1.0),
                hsla(38. / 360., 0.92, 0.56, 1.0),
                hsla(280. / 360., 0.72, 0.62, 1.0),
                hsla(350. / 360., 0.80, 0.60, 1.0),
            ],
        }
    }

    pub fn light() -> Self {
        Self {
            mode: Mode::Light,
            background: hsla(0., 0., 0.985, 1.0),
            foreground: hsla(240. / 360., 0.08, 0.12, 1.0),
            card: hsla(0., 0., 1.0, 1.0),
            card_foreground: hsla(240. / 360., 0.08, 0.12, 1.0),
            popover: hsla(0., 0., 1.0, 1.0),
            popover_foreground: hsla(240. / 360., 0.08, 0.12, 1.0),
            primary: hsla(212. / 360., 0.90, 0.48, 1.0),
            primary_foreground: hsla(0., 0., 1.0, 1.0),
            secondary: hsla(240. / 360., 0.05, 0.93, 1.0),
            secondary_foreground: hsla(240. / 360., 0.08, 0.15, 1.0),
            muted: hsla(240. / 360., 0.05, 0.95, 1.0),
            muted_foreground: hsla(240. / 360., 0.05, 0.45, 1.0),
            accent: hsla(240. / 360., 0.05, 0.91, 1.0),
            accent_foreground: hsla(240. / 360., 0.08, 0.12, 1.0),
            destructive: hsla(0., 0.72, 0.50, 1.0),
            destructive_foreground: hsla(0., 0., 1.0, 1.0),
            border: hsla(240. / 360., 0.06, 0.87, 1.0),
            input: hsla(240. / 360., 0.06, 0.87, 1.0),
            ring: hsla(212. / 360., 0.90, 0.48, 1.0),
            chart: [
                hsla(212. / 360., 0.90, 0.48, 1.0),
                hsla(160. / 360., 0.68, 0.40, 1.0),
                hsla(38. / 360., 0.90, 0.48, 1.0),
                hsla(280. / 360., 0.65, 0.52, 1.0),
                hsla(350. / 360., 0.75, 0.52, 1.0),
            ],
        }
    }

    pub fn is_dark(&self) -> bool {
        self.mode == Mode::Dark
    }

    pub fn of(cx: &App) -> Theme {
        cx.try_global::<Theme>()
            .copied()
            .unwrap_or_else(Theme::dark)
    }

    pub fn radius_3xl(&self) -> gpui::Pixels {
        gpui::px(20.)
    }
}

pub fn init(cx: &mut App, mode: Mode) {
    set_mode(cx, mode);
    crate::toast::init(cx);
}

pub fn set_mode(cx: &mut App, mode: Mode) {
    let theme = match mode {
        Mode::Light => Theme::light(),
        Mode::Dark => Theme::dark(),
    };
    cx.set_global(theme);
}

pub fn mode_for(appearance: WindowAppearance) -> Mode {
    match appearance {
        WindowAppearance::Light | WindowAppearance::VibrantLight => Mode::Light,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Mode::Dark,
    }
}

pub fn root(cx: &App) -> gpui::Div {
    let t = Theme::of(cx);
    gpui::div()
        .size_full()
        .bg(t.background)
        .text_color(t.foreground)
}

pub fn alpha(mut c: Hsla, a: f32) -> Hsla {
    c.a = (c.a * a).clamp(0.0, 1.0);
    c
}

pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    let ra = a.to_rgb();
    let rb = b.to_rgb();
    gpui::Rgba {
        r: ra.r * inv + rb.r * t,
        g: ra.g * inv + rb.g * t,
        b: ra.b * inv + rb.b * t,
        a: ra.a * inv + rb.a * t,
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_with_white_preserves_blue_hue() {
        let blue = hsla(212. / 360., 0.92, 0.60, 1.0);
        let mixed = mix(blue, gpui::white(), 0.22);
        let rgb = mixed.to_rgb();
        assert!(
            rgb.b > rgb.r && rgb.b > rgb.g,
            "expected blue-dominant RGB, got {rgb:?}"
        );
    }
}

pub fn blend(a: Hsla, b: Hsla, t: f32) -> Hsla {
    mix(a, b, t)
}
