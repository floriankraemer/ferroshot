// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use super::group::{Form, Group};
use super::rows::{Row, choice_row, line};
use super::tab::Tab;
use egui::Ui;
use egui_theme::settings::{ThemeChoice, theme_tiles};
use ferroshot_app::i18n::{Language, t};

pub const INTERFACE: Group = Group {
    tab: Tab::Appearance,
    title: "settings.group.interface",
    terms: || vec!["settings.language"],
    show: interface,
};

pub const THEME: Group = Group {
    tab: Tab::Appearance,
    title: "settings.theme",
    terms: Vec::new,
    show: theme,
};

fn language_label(language: Language) -> String {
    match language {
        Language::System => t("language.system").to_owned(),
        other => other.native_name().to_owned(),
    }
}

fn interface(ui: &mut Ui, f: &mut Form) {
    let settings = &mut *f.settings;
    let languages = Language::ALL.map(|l| (l, language_label(l)));
    let mut language = Language::from_code(&settings.language).unwrap_or_default();
    let row = Row::new(t("settings.language"));
    choice_row(ui, row, "language", &mut language, &languages);
    settings.language = language.code().to_owned();
}

pub(super) fn themes() -> Vec<ThemeChoice> {
    ThemeChoice::built_in(
        t("appearance.theme_system"),
        t("appearance.theme_dark"),
        t("appearance.theme_light"),
    )
}

fn theme(ui: &mut Ui, f: &mut Form) {
    line(ui, |ui| theme_tiles(ui, &themes(), &mut f.settings.theme));
}
