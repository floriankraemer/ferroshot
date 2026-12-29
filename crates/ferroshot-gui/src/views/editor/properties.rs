// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The strip above the canvas: the current tool, its style and the history. Its height is the same for
//! every tool, so the canvas never moves.

use super::rail::tool_icon;
use super::style_controls::{self, Options, options_for};
use crate::action::Action;
use crate::command::{Command, Keymap};
use crate::icons::{self, Icon};
use crate::theme::{self, CONTROL_HEIGHT};
use crate::views::CONTENT_PADDING;
use crate::views::widgets::{Button, Side, fit_row};
use egui::{Frame, Margin, Panel, Sense, Ui, Vec2};
use ferroshot_app::editor::{Editor, Tool};
use ferroshot_app::i18n::t;

pub const HEIGHT: f32 = 48.0;
const ICON_PT: f32 = 16.0;
/// Labels go in this order when the row gets narrow: the tool name, the slider label with the
/// secondary crop buttons, then "apply" with three of the colours, and last the slider shrinks.
const DROP_LEVELS: usize = 4;

pub fn show(ui: &mut Ui, editor: &mut Editor, keymap: &Keymap, actions: &mut Vec<Action>) {
    let fill = theme::colors(ui.ctx()).panel;
    let above = ((HEIGHT - CONTROL_HEIGHT) / 2.0) as i8;
    let frame = Frame::NONE
        .fill(fill)
        .inner_margin(Margin::symmetric(CONTENT_PADDING, above));
    Panel::top("tool-properties")
        .resizable(false)
        .exact_size(HEIGHT)
        .frame(frame)
        .show(ui, |ui| row(ui, editor, keymap, actions));
}

fn row(ui: &mut Ui, editor: &mut Editor, keymap: &Keymap, actions: &mut Vec<Action>) {
    let tool = editor.tool();
    let wanted: Options = options_for(tool);
    fit_row(ui, DROP_LEVELS, |ui, level, side| match side {
        Side::Start => {
            name(ui, tool, level < 1);
            style_controls::show(ui, editor, wanted, level);
        }
        Side::End => history(ui, editor, keymap, actions),
    });
}

fn name(ui: &mut Ui, tool: Tool, named: bool) {
    if !named {
        return;
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(ICON_PT), Sense::hover());
    let colour = theme::colors(ui.ctx()).text;
    icons::image(ui.ctx(), tool_icon(tool), ICON_PT)
        .tint(colour)
        .paint_at(ui, rect);
    ui.strong(t(tool.label_key()));
}

fn history(ui: &mut Ui, editor: &Editor, keymap: &Keymap, actions: &mut Vec<Action>) {
    let doc = editor.document();
    let buttons = [
        (
            Icon::UNDO,
            "cmd.undo",
            Command::Undo,
            doc.can_undo(),
            Action::Undo,
        ),
        (
            Icon::REDO,
            "cmd.redo",
            Command::Redo,
            doc.can_redo(),
            Action::Redo,
        ),
    ];
    for (icon, key, command, enabled, action) in buttons {
        let shortcut = keymap.text(ui.ctx(), command);
        let button = Button::icon_only(icon, t(key));
        let button = match &shortcut {
            Some(shortcut) => button.shortcut(shortcut),
            None => button,
        };
        if ui.add_enabled(enabled, button).clicked() {
            actions.push(action);
        }
    }
}
