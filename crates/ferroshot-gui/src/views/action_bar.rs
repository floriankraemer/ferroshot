// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The bar below the editor: what to do with the capture.

use super::CONTENT_PADDING;
use super::model::Model;
use super::widgets::{Button, Kind, MenuItem, Side, bar_separator, fit_row, menu, split_button};
use crate::action::Action;
use crate::command::Command;
use crate::icons::Icon;
use crate::theme::CONTROL_HEIGHT;
use egui::{Frame, Margin, RichText, Ui};
use ferroshot_app::i18n::{t, tr};

/// The height of the bar, which the toasts stay above.
pub const HEIGHT: f32 = CONTROL_HEIGHT + 2.0 * CONTENT_PADDING as f32;
/// What can be done with the saved file.
pub const FILE_ENTRIES: [(Icon, &str, Action); 3] = [
    (Icon::COPY_PATH, "cmd.copy_path", Action::CopyPath),
    (Icon::OPEN_FOLDER, "cmd.open_folder", Action::OpenFolder),
    (Icon::OPEN_WITH, "cmd.open_with", Action::OpenWith),
];
const NOTE_MARGIN: Margin = Margin {
    left: 32,
    right: 8,
    top: 4,
    bottom: 4,
};
/// Labels go in this order when the row gets narrow: the size, then "Discard".
const DROP_LEVELS: usize = 2;

/// `zoom` draws the zoom controls at the start of the row.
pub fn show(
    ui: &mut Ui,
    model: &Model<'_>,
    (width, height): (u32, u32),
    mut zoom: impl FnMut(&mut Ui),
    actions: &mut Vec<Action>,
) {
    let (w, h) = (width.to_string(), height.to_string());
    let size = tr("region.size", &[("w", &w), ("h", &h)]);
    fit_row(ui, DROP_LEVELS, |ui, level, side| match side {
        Side::Start => {
            zoom(ui);
            if level < 1 {
                ui.label(RichText::new(&size).small().weak());
            }
        }
        Side::End => {
            discard(ui, level < 2, actions);
            bar_separator(ui);
            copy(ui, model, actions);
            save(ui, model, actions);
        }
    });
}

fn discard(ui: &mut Ui, named: bool, actions: &mut Vec<Action>) {
    let name = t("command.discard");
    let button = Button::new(name)
        .text(named.then_some(name))
        .icon(Icon::DISCARD)
        .kind(Kind::Ghost);
    let button = if named { button } else { button.hint(name) };
    if ui.add(button).clicked() {
        actions.push(Action::Discard);
    }
}

fn copy(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let (icon, key) = if model.copied {
        (Icon::APPLY, "ui.copied")
    } else {
        (Icon::COPY, "ui.copy")
    };
    let shortcut = model.shortcut(ui, Command::Copy);
    let button = Button::new(t(key))
        .icon(icon)
        .kind(Kind::Primary)
        .hint(t("cmd.copy"));
    let button = match &shortcut {
        Some(shortcut) => button.shortcut(shortcut),
        None => button,
    };
    if ui.add(button).clicked() {
        actions.push(Action::CopyToClipboard);
    }
}

fn save(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let shortcut = model.shortcut(ui, Command::Save);
    let main = Button::new(t("cmd.save"))
        .icon(Icon::SAVE)
        .kind(Kind::Primary);
    let main = match &shortcut {
        Some(shortcut) => main.shortcut(shortcut),
        None => main,
    };
    let more = Button::icon_only(Icon::CHEVRON_UP, t("ui.save_more")).kind(Kind::Primary);
    let (saved, more) = split_button(ui, main, more);
    if saved.clicked() {
        actions.push(Action::Save);
    }
    menu(&more, |ui| save_menu(ui, model, actions));
}

fn save_menu(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let shortcut = model.shortcut(ui, Command::SaveAs);
    let save_as = MenuItem::new(Icon::SAVE_AS, t("cmd.save_as"));
    let save_as = match &shortcut {
        Some(shortcut) => save_as.shortcut(shortcut),
        None => save_as,
    };
    if ui.add(save_as).clicked() {
        actions.push(Action::SaveAs);
    }
    ui.separator();
    for (icon, key, action) in FILE_ENTRIES {
        let item = MenuItem::new(icon, t(key));
        if ui.add_enabled(model.saved_file, item).clicked() {
            actions.push(action);
        }
    }
    if !model.saved_file {
        // Lined up with the labels of the items above.
        Frame::NONE.inner_margin(NOTE_MARGIN).show(ui, |ui| {
            ui.label(RichText::new(t("ui.after_saving")).small().weak());
        });
    }
}
