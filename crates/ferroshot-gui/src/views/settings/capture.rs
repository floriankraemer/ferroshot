// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use super::group::{Form, Group};
use super::rows::{Row, choice_row, slider_row, toggle_row};
use super::tab::Tab;
use crate::views::widgets::ValueSlider;
use egui::Ui;
use ferroshot_app::i18n::{t, tn};
use ferroshot_app::mode::ModeChoice;
use ferroshot_core::settings::{MAX_DELAY_MS, Settings};

pub const TRIGGER: Group = Group {
    tab: Tab::Capture,
    title: "settings.group.trigger",
    terms: || {
        vec![
            "settings.default_mode",
            "settings.delay",
            "capture.on_click",
        ]
    },
    show: trigger,
};

pub const CONTENT: Group = Group {
    tab: Tab::Capture,
    title: "settings.group.content",
    terms: || {
        vec![
            "settings.include_pointer",
            "settings.include_decorations",
            "settings.include_shadow",
        ]
    },
    show: content,
};

fn trigger(ui: &mut Ui, f: &mut Form) {
    mode(ui, f.settings, f.monitors);
    delay(ui, f.settings);
    let row = Row::new(t("capture.on_click")).help(t("help.on_click"));
    toggle_row(ui, row, &mut f.settings.capture_on_click);
}

fn content(ui: &mut Ui, f: &mut Form) {
    let settings = &mut *f.settings;
    let row = Row::new(t("settings.include_pointer"));
    toggle_row(ui, row, &mut settings.include_pointer);
    let row = Row::new(t("settings.include_decorations")).help(t("help.decorations"));
    toggle_row(ui, row, &mut settings.include_decorations);
    let row = Row::new(t("settings.include_shadow")).help(t("help.shadow"));
    toggle_row(ui, row, &mut settings.include_shadow);
}

fn mode(ui: &mut Ui, settings: &mut Settings, monitors: usize) {
    let current = ModeChoice::of(&settings.default_mode);
    let mut picked = current;
    let options: Vec<_> = ModeChoice::ALL
        .into_iter()
        .filter(|c| c.shown(monitors) == *c || *c == current)
        .map(|c| (c, t(c.name_key(monitors)).to_owned()))
        .collect();
    let row = Row::new(t("settings.default_mode"));
    choice_row(ui, row, "default-mode", &mut picked, &options);
    if picked != current {
        settings.default_mode = picked.mode();
    }
}

fn delay(ui: &mut Ui, settings: &mut Settings) {
    let mut secs = settings.delay_ms / 1000;
    let row = Row::new(t("settings.delay"))
        .help(t("help.delay"))
        .enabled(!settings.capture_on_click);
    let slider = ValueSlider::new(&mut secs, 0..=MAX_DELAY_MS / 1000, t("settings.delay"))
        .format(|secs| tn("settings.delay_value", secs as u64, &[]));
    slider_row(ui, row, slider);
    if secs != settings.delay_ms / 1000 {
        settings.delay_ms = secs * 1000;
    }
}
