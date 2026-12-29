// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The video group of the recording tab. Audio is in `audio.rs`, pointer and keys in `effects.rs`.

use super::fields::{folder_row, template_row};
use super::group::{Form, Group};
use super::rows::{Row, choice_row, info, toggle_row};
use super::tab::Tab;
use crate::action::Action;
use egui::Ui;
use ferroshot_app::clock::{LocalWallClock, WallClock};
use ferroshot_app::i18n::t;
use ferroshot_app::recording::name_preview;
use ferroshot_core::settings::recording::{EffectsMode, RecordingSettings};

pub const VIDEO: Group = Group {
    tab: Tab::Recording,
    title: "record.settings.video",
    terms: || {
        vec![
            "record.settings.save_dir",
            "record.settings.filename_template",
            "record.settings.fps",
            "record.settings.effects_mode",
            "record.settings.wayland_remember",
        ]
    },
    show: video,
};

fn video(ui: &mut Ui, f: &mut Form) {
    let recording = &mut f.settings.recording;
    let label = t("record.settings.save_dir");
    let pick = Action::PickRecordingFolder;
    folder_row(ui, label, &recording.save_dir, pick, f.actions);
    let preview = name_preview(recording, &LocalWallClock.now());
    let label = t("record.settings.filename_template");
    template_row(ui, label, &mut recording.filename_template, &preview);
    info(ui, t("settings.filename_help"));
    format_rows(ui, recording);
    let software = f
        .recording
        .capabilities
        .is_some_and(|c| !c.hardware_encoder);
    if software {
        info(ui, t("record.settings.software_only"));
    }
    if cfg!(target_os = "linux") {
        let row = Row::new(t("record.settings.wayland_remember"));
        let remember = &mut f.settings.recording.wayland_remember_screen;
        toggle_row(ui, row, remember);
    }
}

fn format_rows(ui: &mut Ui, recording: &mut RecordingSettings) {
    let rates = [(30, "30".to_owned()), (60, "60".to_owned())];
    let row = Row::new(t("record.settings.fps"));
    choice_row(ui, row, "record-fps", &mut recording.fps, &rates);
    let modes = [
        (EffectsMode::BurnedIn, t("record.settings.burned_in").into()),
        (
            EffectsMode::SeparateLayer,
            t("record.settings.separate_layer").into(),
        ),
    ];
    let row = Row::new(t("record.settings.effects_mode")).help(t("help.effects_mode"));
    let mode = &mut recording.effects_mode;
    choice_row(ui, row, "record-effects", mode, &modes);
}
