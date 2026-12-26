use super::group::{Form, Group};
use super::rows::{Row, choice_row, line};
use super::tab::Tab;
use super::themes::theme_tiles;
use egui::Ui;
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

fn theme(ui: &mut Ui, f: &mut Form) {
    line(ui, |ui| theme_tiles(ui, &mut f.settings.theme));
}
