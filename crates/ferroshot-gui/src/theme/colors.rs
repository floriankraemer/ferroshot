//! The colours the views paint with: the theme's palette, adjusted until it is readable.
//! Theme files stay free to choose any hue; the contrast ratios are guaranteed here.

use super::{Base, Palette, Theme};
use eframe::egui::{Color32, Context, Id};

const TEXT_RATIO: f64 = 4.5;
const CONTROL_RATIO: f64 = 3.0;
/// egui's oranges are hard to read on light panels and on the lighter dark ones.
const LIGHT_WARNING: Color32 = Color32::from_rgb(0x9A, 0x34, 0x12);
const DARK_WARNING: Color32 = Color32::from_rgb(0xFF, 0xB4, 0x54);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    /// Behind content: canvas, launcher, page.
    pub bg: Color32,
    /// Bars, cards, popups.
    pub panel: Color32,
    /// Buttons and hovered rows.
    pub hi: Color32,
    /// Decorative outlines of buttons and boxes.
    pub border: Color32,
    pub separator: Color32,
    pub text: Color32,
    pub dim: Color32,
    /// Outlines of controls that must be seen: fields, toggles, swatches.
    pub control: Color32,
    /// Accent as a fill or outline.
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    /// Accent as text or a small icon.
    pub accent_text: Color32,
    /// Error as a fill or outline: record and stop buttons.
    pub error: Color32,
    pub on_error: Color32,
    pub error_text: Color32,
    pub warning: Color32,
    pub selected_bg: Color32,
    pub selected_text: Color32,
    /// Backgrounds behind accent, recording and paused content.
    pub tint: Color32,
    pub record_tint: Color32,
    pub paused_tint: Color32,
}

impl Colors {
    pub fn derive(theme: &Theme) -> Self {
        let p = &theme.palette;
        let surfaces = [p.bg, p.panel, p.panel_hi];
        let accent = ensure(p.accent, &surfaces, CONTROL_RATIO);
        let error = ensure(p.error, &surfaces, CONTROL_RATIO);
        let warning = match theme.base {
            Base::Light => LIGHT_WARNING,
            Base::Dark => DARK_WARNING,
        };
        let warning = ensure(warning, &surfaces, TEXT_RATIO);
        Self {
            bg: p.bg,
            panel: p.panel,
            hi: p.panel_hi,
            border: p.border,
            separator: p.separator,
            text: ensure(p.text, &surfaces, TEXT_RATIO),
            dim: ensure(p.dim, &surfaces, TEXT_RATIO),
            control: ensure(p.border, &surfaces, CONTROL_RATIO),
            accent,
            accent_hover: mix(accent, p.text, 0.18),
            on_accent: ink(accent, p),
            accent_text: ensure(p.accent, &surfaces, TEXT_RATIO),
            error,
            on_error: ink(error, p),
            error_text: ensure(p.error, &surfaces, TEXT_RATIO),
            warning,
            selected_bg: p.selection_bg,
            selected_text: ensure(p.selection_text, &[p.selection_bg], TEXT_RATIO),
            tint: mix(p.panel, accent, 0.28),
            record_tint: mix(p.panel, error, 0.16),
            paused_tint: mix(p.panel, warning, 0.2),
        }
    }
}

fn key() -> Id {
    Id::unique("ferroshot-gui-theme-colors")
}

pub(super) fn store(ctx: &Context, colors: Colors) {
    ctx.data_mut(|data| data.insert_temp(key(), colors));
}

/// The colours of the applied theme; those of the default theme before one is applied.
pub fn colors(ctx: &Context) -> Colors {
    ctx.data(|data| data.get_temp(key()))
        .unwrap_or_else(|| Colors::derive(&super::find(super::DEFAULT_THEME)))
}

/// `a` moved towards `b` by `amount` between 0 and 1.
pub fn mix(a: Color32, b: Color32, amount: f32) -> Color32 {
    let channel =
        |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

/// Moves `fg` towards black on a light background, else white, until it reaches `ratio` on all of `bgs`.
fn ensure(fg: Color32, bgs: &[Color32], ratio: f64) -> Color32 {
    let light = bgs.first().is_some_and(|bg| luminance(*bg) > 0.18);
    let pole = if light {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    let readable = |c: &Color32| bgs.iter().all(|bg| contrast(*c, *bg) >= ratio);
    (0..=20u8)
        .map(|step| mix(fg, pole, f32::from(step) / 20.0))
        .find(readable)
        .unwrap_or(pole)
}

/// Whichever of the theme's background and text, black and white contrasts most with `fill`.
pub fn ink(fill: Color32, palette: &Palette) -> Color32 {
    [palette.bg, palette.text, Color32::BLACK, Color32::WHITE]
        .into_iter()
        .max_by(|a, b| contrast(fill, *a).total_cmp(&contrast(fill, *b)))
        .unwrap_or(palette.text)
}

fn luminance(c: Color32) -> f64 {
    let lin = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio of two colors.
pub fn contrast(a: Color32, b: Color32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_readable(id: &str, fg: Color32, bg: Color32, ratio: f64) {
        let got = contrast(fg, bg);
        assert!(got >= ratio, "{id} {fg:?} on {bg:?}: {got:.2} < {ratio}");
    }

    fn pairs(c: &Colors) -> Vec<(Color32, Color32, f64)> {
        let surfaces = [c.bg, c.panel, c.hi];
        let texts = [c.text, c.dim, c.accent_text, c.error_text, c.warning];
        let controls = [c.control, c.accent, c.error];
        let on = |colors: &[Color32], ratio| {
            let pair = |fg: &Color32| surfaces.map(|bg| (*fg, bg, ratio));
            colors.iter().flat_map(pair).collect::<Vec<_>>()
        };
        let fills = [
            (c.on_accent, c.accent, TEXT_RATIO),
            (c.on_error, c.error, TEXT_RATIO),
            (c.selected_text, c.selected_bg, TEXT_RATIO),
        ];
        [
            on(&texts, TEXT_RATIO),
            on(&controls, CONTROL_RATIO),
            fills.to_vec(),
        ]
        .concat()
    }

    #[test]
    fn every_theme_is_readable() {
        for theme in super::super::all() {
            for (fg, bg, ratio) in pairs(&Colors::derive(theme)) {
                assert_readable(&theme.id, fg, bg, ratio);
            }
        }
    }

    #[test]
    fn a_readable_color_is_kept() {
        let kept = ensure(Color32::WHITE, &[Color32::BLACK], TEXT_RATIO);
        assert_eq!(kept, Color32::WHITE);
    }
}
