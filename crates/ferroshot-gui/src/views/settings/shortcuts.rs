// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use super::group::{Form, Group, Typed};
use super::rows::{Row, warning};
use super::tab::Tab;
use crate::command::{BindingError, COMMANDS, Def, check};
use egui::Ui;
use egui_theme::settings::fields::{ShortcutEdit, shortcut_row};
use ferroshot_app::i18n::{t, tr};
use ferroshot_core::settings::Settings;

pub fn typed_from(settings: &Settings) -> Typed {
    COMMANDS
        .iter()
        .map(|def| (def.id, current(def, settings)))
        .collect()
}

fn current(def: &Def, settings: &Settings) -> String {
    let bound = settings.keymap.get(def.id);
    bound.map_or(def.default, String::as_str).to_owned()
}

pub const GLOBAL: Group = Group {
    tab: Tab::Shortcuts,
    title: "shortcut.global",
    terms: || titles(true),
    show: global,
};

pub const WINDOW: Group = Group {
    tab: Tab::Shortcuts,
    title: "shortcut.window",
    terms: || titles(false),
    show: window,
};

fn titles(global: bool) -> Vec<&'static str> {
    let defs = COMMANDS.iter().filter(|def| def.global == global);
    defs.map(|def| def.title).collect()
}

fn global(ui: &mut Ui, f: &mut Form) {
    if !f.global_hotkeys {
        warning(ui, t("shortcut.wayland"));
    }
    rows(ui, f.settings, f.typed, true);
}

fn window(ui: &mut Ui, f: &mut Form) {
    rows(ui, f.settings, f.typed, false);
}

fn rows(ui: &mut Ui, settings: &mut Settings, typed: &mut Typed, global: bool) {
    for def in COMMANDS.iter().filter(|def| def.global == global) {
        row(ui, def, settings, typed);
    }
}

fn row(ui: &mut Ui, def: &Def, settings: &mut Settings, typed: &mut Typed) {
    let text = typed.entry(def.id).or_default();
    let error = message(check(def, text, &settings.keymap), text);
    let row = Row::new(t(def.title)).error(error.as_deref());
    match shortcut_row(ui, row, text, def.default, t("shortcut.reset")) {
        Some(ShortcutEdit::Typed) => apply(def, text, settings),
        Some(ShortcutEdit::Reset) => {
            settings.keymap.remove(def.id);
        }
        None => {}
    }
}

/// A valid text is stored; a text equal to the default is not stored at all.
fn apply(def: &Def, text: &str, settings: &mut Settings) {
    if check(def, text, &settings.keymap).is_err() {
        return;
    }
    if text.trim() == def.default {
        settings.keymap.remove(def.id);
        return;
    }
    settings
        .keymap
        .insert(def.id.to_owned(), text.trim().to_owned());
}

fn message(verdict: Result<(), BindingError>, text: &str) -> Option<String> {
    match verdict {
        Ok(()) => None,
        Err(BindingError::Invalid) => Some(t("shortcut.invalid").to_owned()),
        Err(BindingError::Conflict(title)) => {
            Some(tr("hotkey.conflict", &[("key", text), ("other", t(title))]))
        }
    }
}
