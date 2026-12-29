// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use super::fields::{folder_row, template_row};
use super::group::{Form, Group};
use super::rows::{Row, choice_row, info, slider_row};
use super::tab::Tab;
use crate::action::Action;
use crate::views::widgets::ValueSlider;
use egui::Ui;
use ferroshot_app::i18n::t;
use ferroshot_app::output::filename_preview;
use ferroshot_core::encode::ImageFormat;

const FORMATS: [ImageFormat; 4] = [
    ImageFormat::Png,
    ImageFormat::Jpeg,
    ImageFormat::WebP,
    ImageFormat::Bmp,
];

fn has_quality(format: ImageFormat) -> bool {
    matches!(format, ImageFormat::Jpeg | ImageFormat::WebP)
}

pub const OUTPUT: Group = Group {
    tab: Tab::Save,
    title: "settings.output",
    terms: || {
        vec![
            "settings.save_dir",
            "settings.filename_template",
            "save.preview",
            "settings.filename_help",
        ]
    },
    show: output,
};

pub const FORMAT: Group = Group {
    tab: Tab::Save,
    title: "settings.format",
    terms: || vec!["settings.quality"],
    show: format,
};

fn output(ui: &mut Ui, f: &mut Form) {
    let settings = &mut *f.settings;
    let label = t("settings.save_dir");
    folder_row(
        ui,
        label,
        &settings.save_dir,
        Action::PickSaveFolder,
        f.actions,
    );
    let preview = filename_preview(settings, t("app.name"));
    let label = t("settings.filename_template");
    template_row(ui, label, &mut settings.filename_template, &preview);
    info(ui, t("settings.filename_help"));
}

fn format(ui: &mut Ui, f: &mut Form) {
    let settings = &mut *f.settings;
    let formats = FORMATS.map(|format| (format, format.extension().to_uppercase()));
    let row = Row::new(t("settings.format"));
    choice_row(ui, row, "format", &mut settings.format, &formats);
    let row = Row::new(t("settings.quality"))
        .help(t("help.quality"))
        .enabled(has_quality(settings.format));
    let slider = ValueSlider::new(&mut settings.quality, 1..=100, t("settings.quality"));
    slider_row(ui, row, slider);
}
