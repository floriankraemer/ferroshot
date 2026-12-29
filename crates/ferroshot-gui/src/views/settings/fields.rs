// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Rows that pick a folder or name files, shared by the save and recording pages.

use super::rows::Row;
use crate::action::Action;
use egui::Ui;
use egui_theme::settings::fields;
use ferroshot_app::i18n::t;
use std::path::Path;

pub fn folder_row(ui: &mut Ui, label: &str, dir: &Path, pick: Action, actions: &mut Vec<Action>) {
    if fields::folder_row(ui, label, dir, t("save.choose_folder")) {
        actions.push(pick);
    }
}

/// A file name template, with what it currently produces below the label.
pub fn template_row(ui: &mut Ui, label: &str, template: &mut String, preview: &str) {
    let help = format!("{}: {preview}", t("save.preview"));
    fields::text_row(ui, Row::new(label).help(help.as_str()), template);
}
