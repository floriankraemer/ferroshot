//! The panels behind the delay and options buttons of the capture bar.

use super::widgets::{Segment, segmented, setting_row, toggle};
use crate::action::{Kind, Options};
use egui::style::HandleShape;
use egui::{Id, RichText, Slider, Ui};
use ferroshot_app::i18n::{t, tn};
use ferroshot_core::settings::MAX_DELAY_MS;

const SWITCH_WIDTH: f32 = 36.0;
const SLIDER_WIDTH: f32 = 190.0;
const SLIDER_HEIGHT: f32 = 20.0;
const QUICK_DELAYS: [u32; 4] = [0, 3, 5, 10];

/// Waiting for a click replaces the delay, for screenshots only.
fn on_click(kind: Kind, options: Options) -> bool {
    kind == Kind::Screenshot && options.on_click
}

/// What the delay button says when there is room, and when there is not.
pub fn delay_texts(kind: Kind, options: Options) -> (String, Option<String>) {
    if on_click(kind, options) {
        return (t("capture.on_click").to_owned(), None);
    }
    let secs = options.delay_secs;
    if secs == 0 {
        return (t("ui.no_delay").to_owned(), None);
    }
    let full = tn("settings.delay_value", secs.into(), &[]);
    (full, Some(secs.to_string()))
}

fn switch(ui: &mut Ui, key: &'static str, help: Option<&'static str>, on: &mut bool) {
    setting_row(ui, t(key), help.map(t), SWITCH_WIDTH, |ui| {
        toggle(ui, on, t(key));
    });
}

pub fn options(ui: &mut Ui, kind: Kind, options: &mut Options) {
    if kind == Kind::Recording {
        switch(
            ui,
            "record.settings.highlight",
            None,
            &mut options.highlight,
        );
        let animate = "record.settings.click_animation";
        switch(ui, animate, None, &mut options.click_animation);
        switch(
            ui,
            "record.settings.click_sound",
            None,
            &mut options.click_sound,
        );
        switch(
            ui,
            "record.settings.show_keys",
            None,
            &mut options.show_keys,
        );
        return;
    }
    let pointer = "settings.include_pointer";
    switch(ui, pointer, None, &mut options.pointer);
    let decorations = "settings.include_decorations";
    switch(
        ui,
        decorations,
        Some("help.decorations"),
        &mut options.decorations,
    );
    let shadow = "settings.include_shadow";
    switch(ui, shadow, Some("help.shadow"), &mut options.shadow);
    switch(ui, "capture.quit_after", None, &mut options.quit_after);
}

pub fn delay(ui: &mut Ui, kind: Kind, options: &mut Options) {
    let title = ui.strong(t("settings.delay")).id;
    ui.label(RichText::new(t("help.delay")).small().weak());
    let enabled = !on_click(kind, *options);
    ui.add_enabled_ui(enabled, |ui| seconds(ui, title, &mut options.delay_secs));
    if kind == Kind::Screenshot {
        ui.separator();
        let help = Some("help.on_click");
        switch(ui, "capture.on_click", help, &mut options.on_click);
    }
}

fn seconds(ui: &mut Ui, title: Id, secs: &mut u32) {
    let text = |secs: u32| tn("settings.delay_value", secs.into(), &[]);
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = SLIDER_WIDTH;
        ui.spacing_mut().interact_size.y = SLIDER_HEIGHT;
        let slider = Slider::new(secs, 0..=MAX_DELAY_MS / 1000)
            .handle_shape(HandleShape::Circle)
            .trailing_fill(true)
            .show_value(false);
        ui.add(slider).labelled_by(title);
        ui.label(text(*secs));
    });
    let names = QUICK_DELAYS.map(|n| n.to_string());
    let segments: Vec<_> = QUICK_DELAYS
        .iter()
        .zip(&names)
        .map(|(n, name)| Segment::new(*n, name).min_width(44.0))
        .collect();
    if let Some(picked) = segmented(ui, *secs, &segments) {
        *secs = picked;
    }
}
