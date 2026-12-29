// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use super::group::{Form, Group};
use super::rows::{Row, choice_row, toggle_row};
use super::tab::Tab;
use egui::Ui;
use ferroshot_app::i18n::t;
use ferroshot_core::settings::{AfterCapture, OnLaunch};

pub const LAUNCH: Group = Group {
    tab: Tab::General,
    title: "launch.title",
    terms: || vec!["general.remember_mode"],
    show: launch,
};

pub const AFTER: Group = Group {
    tab: Tab::General,
    title: "after.title",
    terms: || vec!["capture.quit_after"],
    show: after,
};

fn launch(ui: &mut Ui, f: &mut Form) {
    let launch = [
        (OnLaunch::ShowWindow, t("launch.show").to_owned()),
        (OnLaunch::TakeScreenshot, t("launch.take").to_owned()),
    ];
    let settings = &mut *f.settings;
    let row = Row::new(t("launch.title"));
    choice_row(ui, row, "on-launch", &mut settings.on_launch, &launch);
    let remember = Row::new(t("general.remember_mode")).help(t("help.remember_mode"));
    toggle_row(ui, remember, &mut settings.remember_mode);
}

fn after(ui: &mut Ui, f: &mut Form) {
    let named = |key: &'static str| t(key).to_owned();
    let choices = [
        (AfterCapture::OpenEditor, named("after.open_editor")),
        (AfterCapture::Save, named("after.save")),
        (
            AfterCapture::CopyToClipboard,
            named("after.copy_to_clipboard"),
        ),
        (AfterCapture::SaveAndCopy, named("after.save_and_copy")),
    ];
    let settings = &mut *f.settings;
    let row = Row::new(t("after.title"));
    choice_row(ui, row, "after", &mut settings.after_capture, &choices);
    let quit = Row::new(t("capture.quit_after"));
    toggle_row(ui, quit, &mut settings.quit_after_output);
}
