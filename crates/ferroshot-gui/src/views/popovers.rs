// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The panels behind the delay and options buttons of the capture bar.

use super::widgets::{Segment, ValueSlider, segmented, setting_row, toggle};
use crate::action::{Kind, Options};
use egui::{RichText, Ui};
use ferroshot_app::i18n::{t, tn};
use ferroshot_core::settings::MAX_DELAY_MS;

const SWITCH_WIDTH: f32 = 36.0;
const SLIDER_WIDTH: f32 = 190.0;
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
    setting_row(ui, t(key), help.map(t), SWITCH_WIDTH, |ui, _| {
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
    ui.strong(t("settings.delay"));
    ui.label(RichText::new(t("help.delay")).small().weak());
    let enabled = !on_click(kind, *options);
    ui.add_enabled_ui(enabled, |ui| seconds(ui, &mut options.delay_secs));
    if kind == Kind::Screenshot {
        ui.separator();
        let help = Some("help.on_click");
        switch(ui, "capture.on_click", help, &mut options.on_click);
    }
}

fn seconds(ui: &mut Ui, secs: &mut u32) {
    let slider = ValueSlider::new(secs, 0..=MAX_DELAY_MS / 1000, t("settings.delay"))
        .width(SLIDER_WIDTH)
        .format(|secs| tn("settings.delay_value", secs as u64, &[]));
    ui.add(slider);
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
