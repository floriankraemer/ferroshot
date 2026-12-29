// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Shown while no capture is open: one card per capture mode. A click captures at once.

use super::diagram::mode_diagram;
use super::mode_command;
use super::model::Model;
use super::widgets::{Button, Card, Kind as Look, StartScreen, start_screen};
use crate::action::{Action, ExportAction, RecordAction};
use crate::command::Command;
use crate::icons::Icon;
use crate::theme::{self, CONTROL_HEIGHT, GAP};
use egui::{ScrollArea, Ui};
use ferroshot_app::i18n::t;
use ferroshot_app::mode::ModeChoice;

fn card(ui: &Ui, model: &Model<'_>, mode: ModeChoice) -> Card<'static> {
    let recording = model.is_recording_kind();
    let obstacle = model.obstacle(mode).filter(|_| recording);
    let help = match &obstacle {
        Some(obstacle) => obstacle.text_key(),
        None => mode.help_key(model.monitors(), recording),
    };
    Card {
        name: t(mode.name_key(model.monitors())),
        help: t(help),
        keys: keys(ui, model, mode),
        last: mode == model.shown_mode(),
        enabled: obstacle.is_none(),
    }
}

/// The last used card also shows the shortcut of the main action.
fn keys(ui: &Ui, model: &Model<'_>, mode: ModeChoice) -> Vec<String> {
    let last = mode == model.shown_mode();
    let recording = model.is_recording_kind();
    let main = if recording {
        Command::RecordToggle
    } else {
        Command::TakeScreenshot
    };
    let own = (!recording).then(|| mode_command(mode));
    [last.then_some(main), own]
        .into_iter()
        .flatten()
        .filter_map(|command| model.shortcut(ui, command))
        .collect()
}

pub fn show(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| content(ui, model, actions));
}

fn content(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let colors = theme::colors(ui.ctx());
    let recording = model.is_recording_kind();
    let modes: Vec<_> = ModeChoice::offered(model.monitors()).collect();
    let cards: Vec<_> = modes.iter().map(|mode| card(ui, model, *mode)).collect();
    let (title, tone, below) = if recording {
        ("launcher.title_record", colors.error, CONTROL_HEIGHT)
    } else {
        ("launcher.title_screenshot", colors.accent, 0.0)
    };
    let screen = StartScreen {
        title: t(title),
        cards: &cards,
        tone,
        below,
    };
    let clicked = start_screen(ui, &screen, |ui, index, width| {
        mode_diagram(ui, modes[index], model.monitors(), tone, width);
    });
    if let Some(index) = clicked {
        capture(model, modes[index], actions);
    }
    if recording {
        projects(ui, model, actions);
    }
}

fn capture(model: &Model<'_>, mode: ModeChoice, actions: &mut Vec<Action>) {
    if mode != model.shown_mode() {
        actions.push(Action::SetMode(mode));
    }
    actions.push(if model.is_recording_kind() {
        Action::Record(RecordAction::Toggle)
    } else {
        Action::TakeScreenshot
    });
}

/// The ways back to an earlier recording, centred under the cards.
fn projects(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let shortcut = model.shortcut(ui, Command::OpenProject);
    let open = Button::new(t("record.open_project"))
        .icon(Icon::OPEN_FOLDER)
        .kind(Look::Ghost);
    let open = match &shortcut {
        Some(shortcut) => open.shortcut(shortcut),
        None => open,
    };
    let export = model.recording.exportable.then(|| {
        Button::new(t("record.open_export"))
            .icon(Icon::FILM)
            .kind(Look::Ghost)
    });
    let width = open.width(ui) + export.as_ref().map_or(0.0, |b| GAP + b.width(ui));
    let indent = ((ui.available_width() - width) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(indent);
        if ui.add(open).clicked() {
            actions.push(Action::Export(ExportAction::Browse));
        }
        if export.is_some_and(|button| ui.add(button).clicked()) {
            actions.push(Action::Export(ExportAction::Open));
        }
    });
}
