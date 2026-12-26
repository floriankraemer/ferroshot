//! Themes are TOML files in `themes/`, embedded at build time. A theme is a base (dark or light) plus a palette.

mod colors;

pub use colors::{Colors, colors, contrast, mix};

use eframe::egui::{
    self, Color32, Context, CornerRadius, FontId, Stroke, TextStyle, Theme as SystemTheme, Visuals,
    vec2,
};
use ferroshot_app::i18n::t;
use serde::{Deserialize, Deserializer, de};
use std::sync::OnceLock;

pub const DEFAULT_THEME: &str = "dark";
/// Settings id that follows the operating system's light or dark mode.
pub const SYSTEM: &str = "system";
const SYSTEM_LIGHT: &str = "light";

/// Pairs each id with its embedded `themes/<id>.toml`.
macro_rules! builtin_themes {
    ($($id:literal),* $(,)?) => {
        &[$(($id, include_str!(concat!("../themes/", $id, ".toml")))),*]
    };
}

const BUILTIN: &[(&str, &str)] = builtin_themes![
    "dark",
    "light",
    "nord-dark",
    "nord-light",
    "solarized-dark",
    "solarized-light",
    "dracula",
    "gruvbox-dark",
    "gruvbox-light",
    "high-contrast",
    "vscode-dark",
    "vscode-light",
    "one-dark",
    "one-light",
    "github-dark",
    "github-light",
    "monokai",
    "tokyo-night",
    "catppuccin-mocha",
    "catppuccin-latte",
    "night-owl",
    "cobalt2",
    "synthwave-84",
    "palenight",
    "ayu-mirage",
    "rose-pine",
    "rose-pine-dawn",
    "everforest-dark",
    "kanagawa",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Base {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Palette {
    #[serde(deserialize_with = "hex")]
    pub bg: Color32,
    #[serde(deserialize_with = "hex")]
    pub panel: Color32,
    #[serde(deserialize_with = "hex")]
    pub panel_hi: Color32,
    #[serde(deserialize_with = "hex")]
    pub border: Color32,
    #[serde(deserialize_with = "hex")]
    pub text: Color32,
    #[serde(deserialize_with = "hex")]
    pub dim: Color32,
    #[serde(deserialize_with = "hex")]
    pub accent: Color32,
    #[serde(deserialize_with = "hex")]
    pub error: Color32,
    #[serde(deserialize_with = "hex")]
    pub faint: Color32,
    #[serde(deserialize_with = "hex")]
    pub separator: Color32,
    #[serde(deserialize_with = "hex")]
    pub selection_bg: Color32,
    #[serde(deserialize_with = "hex")]
    pub selection_text: Color32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct ThemeFile {
    name: String,
    base: Base,
    #[serde(flatten)]
    palette: Palette,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub base: Base,
    pub palette: Palette,
}

fn hex<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Color32, D::Error> {
    let text = String::deserialize(deserializer)?;
    parse_hex(&text).ok_or_else(|| de::Error::custom(format!("invalid color {text}")))
}

fn parse_hex(text: &str) -> Option<Color32> {
    let digits = text.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let rgb = u32::from_str_radix(digits, 16).ok()?;
    Some(Color32::from_rgb(
        (rgb >> 16) as u8,
        (rgb >> 8) as u8,
        rgb as u8,
    ))
}

pub fn parse(id: &str, text: &str) -> Result<Theme, toml::de::Error> {
    let file: ThemeFile = toml::from_str(text)?;
    Ok(Theme {
        id: id.to_owned(),
        name: file.name,
        base: file.base,
        palette: file.palette,
    })
}

/// Every built-in theme, parsed once.
fn all() -> &'static [Theme] {
    static THEMES: OnceLock<Vec<Theme>> = OnceLock::new();
    THEMES.get_or_init(|| {
        BUILTIN
            .iter()
            .map(|(id, text)| parse(id, text).expect("built-in theme is valid"))
            .collect()
    })
}

/// The built-in theme with `id`, or the default theme when there is none.
pub fn find(id: &str) -> Theme {
    let themes = all();
    themes
        .iter()
        .find(|theme| theme.id == id)
        .or_else(|| themes.iter().find(|theme| theme.id == DEFAULT_THEME))
        .expect("the default theme is built in")
        .clone()
}

/// The theme for a settings id. `system` is dark when the system does not say.
pub fn resolve(id: &str, system: Option<SystemTheme>) -> Theme {
    if id != SYSTEM {
        return find(id);
    }
    find(match system {
        Some(SystemTheme::Light) => SYSTEM_LIGHT,
        _ => DEFAULT_THEME,
    })
}

/// Every id the settings offer with its display name: `system` first, then the built-in themes.
pub fn choices() -> Vec<(&'static str, String)> {
    let system = (SYSTEM, t("appearance.theme_system").to_owned());
    let themes = BUILTIN.iter().map(|(id, _)| (*id, display_name(id)));
    std::iter::once(system).chain(themes).collect()
}

/// Display name of a built-in theme id: translated for dark and light, the file's `name` otherwise.
fn display_name(id: &str) -> String {
    match id {
        "dark" => t("appearance.theme_dark").to_owned(),
        "light" => t("appearance.theme_light").to_owned(),
        _ => find(id).name,
    }
}

/// Height of every control.
pub const CONTROL_HEIGHT: f32 = 32.0;
pub const CONTROL_RADIUS: u8 = 6;
pub const BOX_RADIUS: u8 = 8;
pub const GAP: f32 = 8.0;
pub const TEXT_SIZE: f32 = 14.0;
pub const SMALL_TEXT_SIZE: f32 = 12.0;
const HEADING_SIZE: f32 = 18.0;
const DISABLED_ALPHA: f32 = 0.45;

fn set_metrics(style: &mut egui::Style) {
    let sizes = [
        (TextStyle::Small, SMALL_TEXT_SIZE),
        (TextStyle::Body, TEXT_SIZE),
        (TextStyle::Button, TEXT_SIZE),
        (TextStyle::Heading, HEADING_SIZE),
    ];
    for (text_style, size) in sizes {
        style
            .text_styles
            .insert(text_style, FontId::proportional(size));
    }
    style.spacing.item_spacing = vec2(GAP, GAP);
    style.spacing.button_padding = vec2(12.0, 6.0);
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style.spacing.menu_margin = egui::Margin::same(4);
}

fn set_visuals(visuals: &mut Visuals, c: &Colors) {
    visuals.panel_fill = c.panel;
    visuals.window_fill = c.panel;
    visuals.extreme_bg_color = c.bg;
    visuals.override_text_color = Some(c.text);
    visuals.weak_text_color = Some(c.dim);
    visuals.hyperlink_color = c.accent_text;
    visuals.error_fg_color = c.error_text;
    visuals.warn_fg_color = c.warning;
    visuals.disabled_alpha = DISABLED_ALPHA;
    visuals.selection.bg_fill = c.selected_bg;
    visuals.selection.stroke = Stroke::new(1.0, c.accent);
    visuals.window_stroke = Stroke::new(1.0, c.control);
    visuals.window_corner_radius = CornerRadius::same(BOX_RADIUS);
    visuals.menu_corner_radius = CornerRadius::same(BOX_RADIUS);
    set_widgets(&mut visuals.widgets, c);
}

fn set_widgets(widgets: &mut egui::style::Widgets, c: &Colors) {
    for w in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(CONTROL_RADIUS);
        w.expansion = 0.0;
        w.weak_bg_fill = c.hi;
        w.bg_fill = c.hi;
        w.bg_stroke = Stroke::new(1.0, c.border);
    }
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, c.separator);
    widgets.hovered.bg_stroke = Stroke::new(1.0, c.control);
    // egui paints the focused widget as active, so this stroke is its focus ring.
    widgets.active.bg_stroke = Stroke::new(2.0, c.accent);
    widgets.active.weak_bg_fill = c.border;
    widgets.open.weak_bg_fill = c.border;
}

pub fn apply(ctx: &Context, theme: &Theme) {
    let (kind, base) = match theme.base {
        Base::Light => (SystemTheme::Light, Visuals::light()),
        Base::Dark => (SystemTheme::Dark, Visuals::dark()),
    };
    let derived = Colors::derive(theme);
    let mut style = (*ctx.style_of(kind)).clone();
    set_metrics(&mut style);
    style.visuals = base;
    style.visuals.faint_bg_color = theme.palette.faint;
    set_visuals(&mut style.visuals, &derived);
    colors::store(ctx, derived);
    ctx.set_theme(kind);
    ctx.set_style_of(kind, style);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_themes_parse_with_the_matching_base() {
        assert_eq!(find("dark").base, Base::Dark);
        assert_eq!(find("light").base, Base::Light);
        assert_eq!(find("nord-light").base, Base::Light);
    }

    #[test]
    fn built_in_ids_are_unique_and_include_default() {
        let mut ids: Vec<_> = BUILTIN.iter().map(|(id, _)| *id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), BUILTIN.len());
        assert!(ids.contains(&DEFAULT_THEME));
        assert!(ids.contains(&SYSTEM_LIGHT));
    }

    #[test]
    fn every_theme_file_is_built_in() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/themes");
        let files = std::fs::read_dir(dir).unwrap().count();
        assert_eq!(files, BUILTIN.len());
    }

    #[test]
    fn an_unknown_theme_falls_back_to_the_default() {
        assert_eq!(find("missing").id, DEFAULT_THEME);
    }

    #[test]
    fn system_follows_the_os_and_defaults_to_dark() {
        assert_eq!(resolve(SYSTEM, Some(SystemTheme::Light)).id, "light");
        assert_eq!(resolve(SYSTEM, Some(SystemTheme::Dark)).id, "dark");
        assert_eq!(resolve(SYSTEM, None).id, DEFAULT_THEME);
        assert_eq!(
            resolve("nord-dark", Some(SystemTheme::Light)).id,
            "nord-dark"
        );
    }

    #[test]
    fn choices_start_with_system_and_name_every_theme() {
        let choices = choices();
        assert_eq!(choices.len(), BUILTIN.len() + 1);
        assert_eq!(choices[0].0, SYSTEM);
        assert!(choices.iter().all(|(_, name)| !name.is_empty()));
    }

    #[test]
    fn warnings_are_readable_in_every_theme() {
        let ctx = Context::default();
        for theme in all() {
            apply(&ctx, theme);
            let visuals = ctx.global_style().visuals.clone();
            let ratio = contrast(visuals.warn_fg_color, visuals.panel_fill);
            assert!(ratio >= 4.5, "{} warning {ratio}", theme.id);
        }
    }

    #[test]
    fn a_malformed_color_is_an_error() {
        assert!(parse("x", &BUILTIN[0].1.replace("#38BDF8", "blue")).is_err());
    }
}
