// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The audio group of the recording tab: which devices to record, how loud, and into which tracks.

use super::group::{Form, Group};
use super::rows::{Row, choice_row, info, slider_row, toggle_row};
use super::tab::Tab;
use crate::action::Action;
use crate::icons::Icon;
use crate::views::widgets::{Button, ValueSlider};
use egui::Ui;
use ferroshot_app::i18n::{t, tr};
use ferroshot_core::settings::recording::{AudioSettings, AudioSource, TrackLayout};
use ferroshot_record::{AudioDevice, AudioKind};

pub const AUDIO: Group = Group {
    tab: Tab::Recording,
    title: "record.settings.audio",
    terms: || {
        vec![
            "record.settings.devices",
            "record.settings.track_layout",
            "record.settings.click_track",
        ]
    },
    show: audio,
};

fn audio(ui: &mut Ui, f: &mut Form) {
    let width = ui.spacing().combo_width;
    Row::new(t("record.settings.devices")).show(ui, width, |ui, _| {
        let refresh = Button::new(t("record.settings.refresh")).icon(Icon::REFRESH);
        if ui.add(refresh).clicked() {
            f.actions.push(Action::RefreshDevices);
        }
    });
    let click_sound = f.settings.recording.cursor.click_sound;
    let settings = &mut f.settings.recording.audio;
    match &f.recording.devices {
        Some(devices) => device_list(ui, settings, devices),
        None => info(ui, t("record.settings.searching")),
    }
    tracks(ui, settings, click_sound);
}

/// The backend names system audio in English, so a single such device is named by the catalog.
fn device_label(device: &AudioDevice, only_system: bool) -> String {
    let key = match device.kind {
        AudioKind::Microphone => "record.settings.microphone",
        AudioKind::System if only_system => {
            return t("record.settings.system_audio_only").to_owned();
        }
        AudioKind::System => "record.settings.system_audio",
    };
    tr(key, &[("name", &device.name)])
}

fn device_list(ui: &mut Ui, settings: &mut AudioSettings, devices: &[AudioDevice]) {
    let systems = devices.iter().filter(|d| d.kind == AudioKind::System);
    let only_system = systems.count() == 1;
    for device in devices {
        let label = device_label(device, only_system);
        let (name, icon) = match device.kind {
            AudioKind::Microphone => (&device.name, Icon::MIC),
            AudioKind::System => (&label, Icon::VOLUME),
        };
        device_rows(ui, settings, &device.id, Row::new(&label).icon(icon), name);
    }
    let missing: Vec<String> = settings
        .devices
        .iter()
        .filter(|chosen| devices.iter().all(|d| d.id != chosen.id))
        .map(|chosen| chosen.id.clone())
        .collect();
    for id in &missing {
        let label = tr("record.settings.missing_device", &[("name", id)]);
        device_rows(ui, settings, id, Row::new(&label), id);
    }
    if devices.is_empty() {
        info(ui, t("record.settings.no_devices"));
    }
}

/// The switch that selects the device and, while selected, its volume.
fn device_rows(ui: &mut Ui, settings: &mut AudioSettings, id: &str, row: Row, name: &str) {
    let position = settings.devices.iter().position(|chosen| chosen.id == id);
    let mut selected = position.is_some();
    toggle_row(ui, row, &mut selected);
    if selected != position.is_some() {
        select(settings, id, selected);
        return;
    }
    let Some(chosen) = position.and_then(|i| settings.devices.get_mut(i)) else {
        return;
    };
    let label = tr("record.settings.volume", &[("name", name)]);
    let slider = ValueSlider::new(&mut chosen.volume, 0..=100, &label)
        .format(|volume| format!("{volume} %"));
    slider_row(ui, Row::new(&label).sub(), slider);
}

fn select(settings: &mut AudioSettings, id: &str, selected: bool) {
    settings.devices.retain(|chosen| chosen.id != id);
    if selected {
        settings.devices.push(AudioSource {
            id: id.to_owned(),
            ..AudioSource::default()
        });
    }
}

fn tracks(ui: &mut Ui, settings: &mut AudioSettings, click_sound: bool) {
    let layouts = [
        (TrackLayout::Mixed, t("record.settings.mixed").to_owned()),
        (
            TrackLayout::PerDevice,
            t("record.settings.per_device").to_owned(),
        ),
    ];
    let row = Row::new(t("record.settings.track_layout"));
    let layout = &mut settings.track_layout;
    choice_row(ui, row, "record-layout", layout, &layouts);
    let needs = (!click_sound).then(|| t("record.settings.needs_click_sound"));
    let row = Row::new(t("record.settings.click_track"))
        .help(needs)
        .enabled(click_sound);
    toggle_row(ui, row, &mut settings.separate_click_track);
}
