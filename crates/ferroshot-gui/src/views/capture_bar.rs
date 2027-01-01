// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The bar above the content: screenshot or recording, the mode once a capture is open, the delay,
//! the options and the menus.

use super::action_bar::FILE_ENTRIES;
use super::model::Model;
use super::widgets::segmented;
use super::widgets::{
    Button, Kind as Look, MenuItem, Segment, Side, bar_separator, fit_row, menu, popover,
};
use super::{mode_command, mode_icon, popovers};
use crate::action::{Action, ExportAction, Kind, Options, RecordAction};
use crate::command::Command;
use crate::icons::Icon;
use egui::Ui;
use ferroshot_app::i18n::t;
use ferroshot_app::mode::ModeChoice;

/// Labels go in this order when the row gets narrow: the long button text, the name of the
/// selected mode, the delay, the names of the two kinds.
const DROP_LEVELS: usize = 4;

pub fn show(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let mut options = model.options;
    fit_row(ui, DROP_LEVELS, |ui, level, side| match side {
        Side::Start => {
            if model.capture.is_some() {
                go(ui, model, level < 1, actions);
                bar_separator(ui);
            }
            kind_switch(ui, model, level < 4, actions);
            if model.capture.is_some() {
                modes(ui, model, level < 2, actions);
            }
            delay(ui, model, level < 3, &mut options);
            let trigger = ui.add(Button::icon_only(Icon::OPTIONS, t("ui.options")));
            popover(&trigger, |ui| {
                popovers::options(ui, model.kind, &mut options)
            });
        }
        Side::End => {
            more(ui, model, actions);
            settings(ui, model, actions);
        }
    });
    if options != model.options {
        actions.push(Action::SetOptions(options));
    }
}

fn kind_switch(ui: &mut Ui, model: &Model<'_>, named: bool, actions: &mut Vec<Action>) {
    let segments = [
        Segment::new(Kind::Screenshot, t("ui.screenshot"))
            .icon(Icon::CAMERA)
            .show_name(named),
        Segment::new(Kind::Recording, t("record.title"))
            .icon(Icon::VIDEO)
            .show_name(named),
    ];
    if let Some(kind) = segmented(ui, model.kind, &segments) {
        actions.push(Action::SetKind(kind));
    }
}

/// Picking a segment only selects; the capture starts with the button.
fn modes(ui: &mut Ui, model: &Model<'_>, named: bool, actions: &mut Vec<Action>) {
    let recording = model.is_recording_kind();
    let shown = model.shown_mode();
    let choices: Vec<(ModeChoice, Option<String>)> = ModeChoice::offered(model.monitors())
        .map(|choice| {
            let shortcut = model.shortcut(ui, mode_command(choice));
            (choice, shortcut.filter(|_| !recording))
        })
        .collect();
    let segments: Vec<_> = choices
        .iter()
        .map(|(choice, shortcut)| {
            let segment = Segment::new(*choice, t(choice.name_key(model.monitors())))
                .icon(mode_icon(*choice))
                .show_name(named && *choice == shown)
                .help(t(choice.help_key(model.monitors(), recording)));
            match shortcut {
                Some(shortcut) => segment.shortcut(shortcut),
                None => segment,
            }
        })
        .collect();
    if let Some(choice) = segmented(ui, shown, &segments) {
        actions.push(Action::SetMode(choice));
    }
}

fn delay(ui: &mut Ui, model: &Model<'_>, long: bool, options: &mut Options) {
    let (full, short) = popovers::delay_texts(model.kind, *options);
    let name = format!("{}: {full}", t("settings.delay"));
    let text = if long {
        Some(full.as_str())
    } else {
        short.as_deref()
    };
    let button = Button::new(&name)
        .text(text)
        .icon(Icon::TIMER)
        .trailing(Icon::CHEVRON_DOWN)
        .kind(Look::Ghost)
        .hint(t("settings.delay"));
    let trigger = ui.add(button);
    popover(&trigger, |ui| popovers::delay(ui, model.kind, options));
}

fn more(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let trigger = ui.add(Button::icon_only(Icon::MORE, t("ui.more")));
    menu(&trigger, |ui| {
        saved_file_entries(ui, model, actions);
        let entries = [
            (
                Icon::OPEN_FOLDER,
                "record.open_project",
                Some(Command::OpenProject),
                Action::Export(ExportAction::Browse),
            ),
            (
                Icon::FILM,
                "record.open_export",
                None,
                Action::Export(ExportAction::Open),
            ),
            (
                Icon::SETTINGS,
                "cmd.settings",
                Some(Command::OpenSettings),
                Action::OpenSettings,
            ),
            (Icon::POWER, "cmd.quit", Some(Command::Quit), Action::Quit),
        ];
        for (icon, key, command, action) in entries {
            if action == Action::OpenSettings {
                ui.separator();
            }
            let exportable = model.recording.exportable;
            let enabled = action != Action::Export(ExportAction::Open) || exportable;
            let shortcut = command.and_then(|command| model.shortcut(ui, command));
            let item = MenuItem::new(icon, t(key));
            let item = match &shortcut {
                Some(shortcut) => item.shortcut(shortcut),
                None => item,
            };
            if ui.add_enabled(enabled, item).clicked() {
                actions.push(action);
            }
        }
    });
}

/// Here too, because saving automatically opens no editor with its save menu.
fn saved_file_entries(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    if !model.saved_file {
        return;
    }
    for (icon, key, action) in FILE_ENTRIES {
        if ui.add(MenuItem::new(icon, t(key))).clicked() {
            actions.push(action);
        }
    }
    ui.separator();
}

fn settings(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let shortcut = model.shortcut(ui, Command::OpenSettings);
    let button = Button::icon_only(Icon::SETTINGS, t("cmd.settings"));
    let button = match &shortcut {
        Some(shortcut) => button.shortcut(shortcut),
        None => button,
    };
    if ui.add(button).clicked() {
        actions.push(Action::OpenSettings);
    }
}

fn go(ui: &mut Ui, model: &Model<'_>, long: bool, actions: &mut Vec<Action>) {
    if model.is_recording_kind() {
        return record(ui, model, actions);
    }
    let name = t(if long {
        "capture.take_new"
    } else {
        "cmd.new_capture"
    });
    let shortcut = model.shortcut(ui, Command::TakeScreenshot);
    let button = Button::new(name).icon(Icon::CAMERA).kind(Look::Primary);
    let button = match &shortcut {
        Some(shortcut) => button.shortcut(shortcut),
        None => button,
    };
    if ui.add(button).clicked() {
        actions.push(Action::TakeScreenshot);
    }
}

fn record(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let shortcut = model.shortcut(ui, Command::RecordToggle);
    let button = Button::new(t("record.record"))
        .icon(Icon::RECORD_DOT)
        .kind(Look::Danger);
    let button = match &shortcut {
        Some(shortcut) => button.shortcut(shortcut),
        None => button,
    };
    let obstacle = model.obstacle(model.shown_mode());
    let response = ui.add_enabled(obstacle.is_none(), button);
    if response.clicked() {
        actions.push(Action::Record(RecordAction::Toggle));
    }
    if let Some(obstacle) = obstacle {
        response.on_disabled_hover_text(t(obstacle.text_key()));
    }
}
