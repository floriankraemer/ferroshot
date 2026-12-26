//! The rows that style the pointer effects and the key display, shared by the effects page and the
//! export window.

use super::anchor::anchor_row;
use super::rows::{Row, choice_row, slider_row, toggle_row, warning};
use crate::views::widgets::ValueSlider;
use egui::Ui;
use ferroshot_app::i18n::t;
use ferroshot_core::settings::recording::{CursorEffects, KeyFilter, KeyOverlay, KeyStyle};
use ferroshot_record::InputAccess;

const COLOR_SIZE: [f32; 2] = [48.0, 24.0];

/// Why clicks and keys cannot be recorded, as a catalog key; `None` when they can, or when that is
/// not known yet.
pub fn input_blocked(access: Option<InputAccess>, opted_in: bool) -> Option<&'static str> {
    match access? {
        InputAccess::Available | InputAccess::NeedsPermission => None,
        InputAccess::NeedsOptIn if opted_in => None,
        InputAccess::NeedsOptIn => Some("record.settings.needs_opt_in"),
        InputAccess::Unavailable => Some("record.settings.input_unavailable"),
    }
}

fn percent(value: f64) -> String {
    format!("{value} %")
}

/// The pointer effects that are drawn into the video.
pub fn cursor_rows(ui: &mut Ui, cursor: &mut CursorEffects, clicks_available: bool) {
    let row = Row::new(t("record.settings.highlight"));
    toggle_row(ui, row, &mut cursor.highlight);
    highlight_rows(ui, cursor);
    click_rows(ui, cursor, clicks_available);
}

fn highlight_rows(ui: &mut Ui, cursor: &mut CursorEffects) {
    let on = cursor.highlight;
    let sub = |key| Row::new(t(key)).sub().enabled(on);
    let row = sub("record.settings.highlight_colour");
    color_row(ui, row, &mut cursor.colour.0);
    let key = "record.settings.highlight_opacity";
    let slider = ValueSlider::new(&mut cursor.opacity, 0..=100, t(key)).format(percent);
    slider_row(ui, sub(key), slider);
    let key = "record.settings.highlight_radius";
    let slider = ValueSlider::new(&mut cursor.radius, 8..=200, t(key));
    slider_row(ui, sub(key), slider);
}

fn color_row(ui: &mut Ui, row: Row, colour: &mut [u8; 3]) {
    row.show(ui, COLOR_SIZE[0], |ui, name| {
        ui.spacing_mut().interact_size = COLOR_SIZE.into();
        ui.color_edit_button_srgb(colour).labelled_by(name);
    });
}

/// A switch that needs input events. One already on can still be turned off without them.
fn input_switch(ui: &mut Ui, value: &mut bool, label: &str, available: bool) {
    let row = Row::new(label).enabled(available || *value);
    toggle_row(ui, row, value);
}

fn click_rows(ui: &mut Ui, cursor: &mut CursorEffects, available: bool) {
    let animation = t("record.settings.click_animation");
    input_switch(ui, &mut cursor.click_animation, animation, available);
    let row = Row::new(t("record.settings.click_colour"))
        .sub()
        .enabled(cursor.click_animation);
    color_row(ui, row, &mut cursor.click_colour.0);
}

/// The click sound, which goes into the audio while recording.
pub fn sound_rows(ui: &mut Ui, cursor: &mut CursorEffects, clicks_available: bool) {
    let sound = t("record.settings.click_sound");
    input_switch(ui, &mut cursor.click_sound, sound, clicks_available);
    let key = "record.settings.click_volume";
    let row = Row::new(t(key)).sub().enabled(cursor.click_sound);
    let slider = ValueSlider::new(&mut cursor.click_volume, 0..=100, t(key)).format(percent);
    slider_row(ui, row, slider);
}

/// The switch that shows keys, with the privacy warning below it.
pub fn show_keys(ui: &mut Ui, keys: &mut KeyOverlay, available: bool) {
    let label = t("record.settings.show_keys");
    input_switch(ui, &mut keys.show, label, available);
    warning(ui, t("record.settings.privacy"));
}

/// How the keys look; `available` is false where they cannot be recorded.
pub fn key_rows(ui: &mut Ui, keys: &mut KeyOverlay, available: bool) {
    let on = available && keys.show;
    let sub = |key| Row::new(t(key)).sub().enabled(on);
    filter_row(ui, sub("record.settings.filter"), keys);
    anchor_row(ui, sub("record.settings.anchor"), &mut keys.anchor);
    let key = "record.settings.margin";
    let slider = ValueSlider::new(&mut keys.margin, 0..=1000, t(key)).logarithmic();
    slider_row(ui, sub(key), slider);
    let key = "record.settings.key_size";
    let slider = ValueSlider::new(&mut keys.size, 16..=200, t(key));
    slider_row(ui, sub(key), slider);
    style_row(ui, sub("record.settings.key_style"), keys);
    let key = "record.settings.key_opacity";
    let slider = ValueSlider::new(&mut keys.opacity, 10..=100, t(key)).format(percent);
    slider_row(ui, sub(key), slider);
    let key = "record.settings.display_ms";
    let slider = ValueSlider::new(&mut keys.display_ms, 200..=10_000, t(key)).logarithmic();
    slider_row(ui, sub(key), slider);
}

fn filter_row(ui: &mut Ui, row: Row, keys: &mut KeyOverlay) {
    let named = |key: &'static str| t(key).to_owned();
    let filters = [
        (
            KeyFilter::ShortcutsOnly,
            named("record.settings.shortcuts_only"),
        ),
        (KeyFilter::All, named("record.settings.all_keys")),
    ];
    choice_row(ui, row, "key-filter", &mut keys.filter, &filters);
}

fn style_row(ui: &mut Ui, row: Row, keys: &mut KeyOverlay) {
    let named = |key: &'static str| t(key).to_owned();
    let styles = [
        (KeyStyle::Dark, named("record.settings.style_dark")),
        (KeyStyle::Light, named("record.settings.style_light")),
        (KeyStyle::Outline, named("record.settings.style_outline")),
    ];
    choice_row(ui, row, "key-style", &mut keys.style, &styles);
}
