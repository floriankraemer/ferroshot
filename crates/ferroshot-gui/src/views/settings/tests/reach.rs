// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Every setting has a control somewhere in the window.

use super::*;
use egui::accesskit::Role;

/// The control of each field of `Settings`, by tab, role and catalog key of its name.
const CONTROLS: &[(Tab, Role, &str)] = &[
    (Tab::General, Role::ComboBox, "launch.title"),
    (Tab::General, Role::Switch, "general.remember_mode"),
    (Tab::General, Role::ComboBox, "after.title"),
    (Tab::General, Role::Switch, "capture.quit_after"),
    (Tab::Save, Role::Button, "save.choose_folder"),
    (Tab::Save, Role::TextInput, "settings.filename_template"),
    (Tab::Save, Role::ComboBox, "settings.format"),
    (Tab::Save, Role::Slider, "settings.quality"),
    (Tab::Capture, Role::ComboBox, "settings.default_mode"),
    (Tab::Capture, Role::Slider, "settings.delay"),
    (Tab::Capture, Role::Switch, "capture.on_click"),
    (Tab::Capture, Role::Switch, "settings.include_pointer"),
    (Tab::Capture, Role::Switch, "settings.include_decorations"),
    (Tab::Capture, Role::Switch, "settings.include_shadow"),
    (Tab::Recording, Role::Button, "save.choose_folder"),
    (
        Tab::Recording,
        Role::TextInput,
        "record.settings.filename_template",
    ),
    (Tab::Recording, Role::ComboBox, "record.settings.fps"),
    (
        Tab::Recording,
        Role::ComboBox,
        "record.settings.effects_mode",
    ),
    (Tab::Recording, Role::Button, "record.settings.refresh"),
    (
        Tab::Recording,
        Role::ComboBox,
        "record.settings.track_layout",
    ),
    (Tab::Recording, Role::Switch, "record.settings.click_track"),
    (Tab::Effects, Role::Switch, "record.settings.highlight"),
    (
        Tab::Effects,
        Role::Slider,
        "record.settings.highlight_opacity",
    ),
    (
        Tab::Effects,
        Role::Slider,
        "record.settings.highlight_radius",
    ),
    (
        Tab::Effects,
        Role::Switch,
        "record.settings.click_animation",
    ),
    (Tab::Effects, Role::Switch, "record.settings.click_sound"),
    (Tab::Effects, Role::Slider, "record.settings.click_volume"),
    (Tab::Effects, Role::Switch, "record.settings.show_keys"),
    (Tab::Effects, Role::ComboBox, "record.settings.filter"),
    (Tab::Effects, Role::RadioButton, "record.settings.top_left"),
    (
        Tab::Effects,
        Role::RadioButton,
        "record.settings.bottom_right",
    ),
    (Tab::Effects, Role::Slider, "record.settings.margin"),
    (Tab::Effects, Role::Slider, "record.settings.key_size"),
    (Tab::Effects, Role::ComboBox, "record.settings.key_style"),
    (Tab::Effects, Role::Slider, "record.settings.key_opacity"),
    (Tab::Effects, Role::Slider, "record.settings.display_ms"),
    (Tab::Effects, Role::Switch, "record.settings.wayland_access"),
    (Tab::Appearance, Role::ComboBox, "settings.language"),
];

#[test]
fn every_setting_has_its_control() {
    for (tab, role, key) in CONTROLS {
        let harness = on_tab(known(InputAccess::Available), *tab);
        // A combo box is named by the text beside it; the others carry their name.
        let name = i18n::find_in(Language::En, key).expect("the key exists");
        let found = harness.query_all_by_role(*role).any(|node| {
            node.accesskit_node().label().as_deref() == Some(name)
                || node
                    .accesskit_node()
                    .labelled_by()
                    .any(|by| by.label().or_else(|| by.value()).as_deref() == Some(name))
        });
        assert!(found, "{tab:?} {role:?} {key}");
    }
}

#[test]
fn colours_commands_and_themes_are_all_offered() {
    let harness = on_tab(known(InputAccess::Available), Tab::Effects);
    for key in [
        "record.settings.highlight_colour",
        "record.settings.click_colour",
    ] {
        let name = i18n::find_in(Language::En, key).unwrap();
        assert!(harness.query_all_by_label(name).next().is_some(), "{key}");
    }
    let harness = on_tab(RecordingInfo::default(), Tab::Appearance);
    for theme in appearance::themes() {
        harness.get_by_role_and_label(Role::RadioButton, &theme.name);
    }
    let harness = on_tab(RecordingInfo::default(), Tab::Shortcuts);
    let fields = harness.query_all_by_role(Role::TextInput).count();
    assert_eq!(fields, crate::command::COMMANDS.len() + 1);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_offers_to_remember_the_screen() {
    let harness = on_tab(RecordingInfo::default(), Tab::Recording);
    switch(&harness, t("record.settings.wayland_remember"));
}

#[test]
fn a_missing_audio_device_can_still_be_switched_off() {
    let mut harness = on_tab(known(InputAccess::Available), Tab::Recording);
    let gone = ferroshot_core::settings::recording::AudioSource {
        id: "gone".into(),
        ..Default::default()
    };
    harness
        .state_mut()
        .0
        .draft
        .recording
        .audio
        .devices
        .push(gone);
    harness.run_steps(3);
    let label = tr("record.settings.missing_device", &[("name", "gone")]);
    switch(&harness, &label).click();
    harness.run_steps(3);
    let devices = &harness.state().0.settings().recording.audio.devices;
    assert!(devices.is_empty());
}
