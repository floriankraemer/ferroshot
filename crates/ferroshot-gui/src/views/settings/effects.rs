// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The effects tab: what is drawn for the pointer, the clicks and the keys.

use super::group::{Form, Group};
use super::rows::{Row, info, toggle_row, warning};
use super::style::{self, input_blocked};
use super::tab::Tab;
use egui::Ui;
use ferroshot_app::i18n::t;
use ferroshot_app::recording::PERMISSION_COVERS_CLICKS;
use ferroshot_record::InputAccess;

pub const CURSOR: Group = Group {
    tab: Tab::Effects,
    title: "record.settings.cursor",
    terms: || {
        vec![
            "record.settings.highlight",
            "record.settings.highlight_colour",
            "record.settings.highlight_opacity",
            "record.settings.highlight_radius",
            "record.settings.click_animation",
            "record.settings.click_colour",
            "record.settings.click_sound",
            "record.settings.click_volume",
        ]
    },
    show: cursor,
};

pub const KEYS: Group = Group {
    tab: Tab::Effects,
    title: "record.settings.keys",
    terms: || {
        vec![
            "record.settings.show_keys",
            "record.settings.filter",
            "record.settings.anchor",
            "record.settings.margin",
            "record.settings.key_size",
            "record.settings.key_style",
            "record.settings.key_opacity",
            "record.settings.display_ms",
            "record.settings.wayland_access",
        ]
    },
    show: keys,
};

fn blocked(f: &Form) -> Option<&'static str> {
    let access = f.recording.capabilities.map(|c| c.input_events);
    input_blocked(access, f.settings.recording.wayland_input_access)
}

fn cursor(ui: &mut Ui, f: &mut Form) {
    let reason = blocked(f);
    let cursor = &mut f.settings.recording.cursor;
    style::cursor_rows(ui, cursor, reason.is_none());
    style::sound_rows(ui, cursor, reason.is_none());
    if let Some(reason) = reason {
        info(ui, t(reason));
    }
}

fn keys(ui: &mut Ui, f: &mut Form) {
    let reason = blocked(f);
    let keys = &mut f.settings.recording.keys;
    style::show_keys(ui, keys, reason.is_none());
    style::key_rows(ui, keys, reason.is_none());
    if let Some(reason) = reason {
        info(ui, t(reason));
    }
    let access = f.recording.capabilities.map(|c| c.input_events);
    if access == Some(InputAccess::NeedsPermission) && !PERMISSION_COVERS_CLICKS {
        info(ui, t("record.settings.needs_permission"));
    }
    wayland_access(ui, f);
}

/// Whether the Wayland opt-in can be switched, and what to say below it. One already on can always
/// be turned off. `wayland_permission` tells whether a missing permission means `/dev/input`.
pub(super) fn opt_in(
    access: Option<InputAccess>,
    opted_in: bool,
    wayland_permission: bool,
) -> (bool, Option<&'static str>) {
    match access {
        None => (opted_in, None),
        Some(InputAccess::NeedsOptIn) => (true, None),
        Some(InputAccess::NeedsPermission) if wayland_permission => {
            (true, Some("record.settings.input_group"))
        }
        Some(_) => {
            let note = (!opted_in).then_some("record.settings.opt_in_not_needed");
            (opted_in, note)
        }
    }
}

/// Reading `/dev/input` exposes every keystroke, so the risk is spelled out next to the switch.
fn wayland_access(ui: &mut Ui, f: &mut Form) {
    let access = f.recording.capabilities.map(|c| c.input_events);
    let opted_in = &mut f.settings.recording.wayland_input_access;
    let (offered, note) = opt_in(access, *opted_in, PERMISSION_COVERS_CLICKS);
    let row = Row::new(t("record.settings.wayland_access"))
        .help(note.map(t))
        .enabled(offered);
    toggle_row(ui, row, opted_in);
    warning(ui, t("record.settings.wayland_risk"));
}
