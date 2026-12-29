// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The main window: the capture bar over the launcher or the editor with its action bar, or the
//! stage of a countdown or a recording.

use super::editor::{self, EditorViewState};
use super::model::Model;
use super::widgets::bar_frame;
use super::{action_bar, capture_bar, launcher, stage};
use crate::action::Action;
use crate::theme;
use egui::{CentralPanel, Frame, Panel, Ui};
use ferroshot_app::editor::Editor;

pub fn show(
    ui: &mut Ui,
    model: &Model<'_>,
    editor: Option<&mut Editor>,
    state: &mut EditorViewState,
) -> Vec<Action> {
    if let Some(stage) = stage::Stage::of(model) {
        return stage::show(ui, stage, model);
    }
    let colors = theme::colors(ui.ctx());
    let mut actions = Vec::new();
    Panel::top("capture")
        .frame(bar_frame(colors.panel))
        .show(ui, |ui| capture_bar::show(ui, model, &mut actions));
    if let Some(size) = model.capture {
        Panel::bottom("actions")
            .frame(bar_frame(colors.panel))
            .show(ui, |ui| {
                let zoom = |ui: &mut Ui| editor::zoom::show(ui, state);
                action_bar::show(ui, model, size, zoom, &mut actions)
            });
    }
    let fill = if editor.is_some() {
        colors.panel
    } else {
        colors.bg
    };
    CentralPanel::default()
        .frame(Frame::NONE.fill(fill))
        .show(ui, |ui| match editor {
            Some(editor) => actions.extend(editor::show(ui, editor, state, model.keymap)),
            None => launcher::show(ui, model, &mut actions),
        });
    actions
}

#[cfg(test)]
pub mod tests;
