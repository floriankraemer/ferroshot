// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The tools, one column, or two where the window is too low for that.

use crate::command::{Command, Keymap};
use crate::icons::Icon;
use crate::theme::{self, CONTROL_HEIGHT};
use crate::views::widgets::Button;
use egui::{Frame, Margin, Panel, Sense, Ui, vec2};
use ferroshot_app::editor::{Editor, Tool};
use ferroshot_app::i18n::t;

/// The tools as they belong together; a line separates the groups.
const GROUPS: [&[Tool]; 5] = [
    &[Tool::Select],
    &[
        Tool::Pen,
        Tool::Highlighter,
        Tool::Line,
        Tool::Arrow,
        Tool::Rect,
        Tool::Ellipse,
    ],
    &[Tool::Text, Tool::Marker],
    &[Tool::Blur, Tool::Pixelate],
    &[Tool::Crop],
];
const PADDING: i8 = 8;
const SPACING: f32 = 2.0;
const SEPARATOR_HEIGHT: f32 = 9.0;

pub fn tool_icon(tool: Tool) -> Icon {
    match tool {
        Tool::Select => Icon::SELECT,
        Tool::Pen => Icon::PEN,
        Tool::Highlighter => Icon::HIGHLIGHTER,
        Tool::Line => Icon::LINE,
        Tool::Arrow => Icon::ARROW,
        Tool::Rect => Icon::RECT,
        Tool::Ellipse => Icon::ELLIPSE,
        Tool::Text => Icon::TEXT,
        Tool::Marker => Icon::MARKER,
        Tool::Blur => Icon::BLUR,
        Tool::Pixelate => Icon::PIXELATE,
        Tool::Crop => Icon::CROP,
    }
}

fn column_height() -> f32 {
    let tools = Tool::ALL.len() as f32;
    let lines = (GROUPS.len() - 1) as f32;
    tools * CONTROL_HEIGHT + lines * SEPARATOR_HEIGHT + (tools + lines - 1.0) * SPACING
}

pub fn show(ui: &mut Ui, editor: &mut Editor, keymap: &Keymap) {
    let two = ui.available_height() < column_height() + 2.0 * f32::from(PADDING);
    let columns = if two { 2.0 } else { 1.0 };
    let width = columns * CONTROL_HEIGHT + (columns - 1.0) * SPACING + 2.0 * f32::from(PADDING);
    let fill = theme::colors(ui.ctx()).panel;
    Panel::left("tool-rail")
        .resizable(false)
        .exact_size(width)
        .frame(Frame::NONE.fill(fill).inner_margin(Margin::same(PADDING)))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(SPACING, SPACING);
            if two {
                two_columns(ui, editor, keymap);
            } else {
                one_column(ui, editor, keymap);
            }
        });
}

fn one_column(ui: &mut Ui, editor: &mut Editor, keymap: &Keymap) {
    for (index, group) in GROUPS.iter().enumerate() {
        if index > 0 {
            separator(ui);
        }
        for tool in *group {
            button(ui, editor, keymap, *tool);
        }
    }
}

fn two_columns(ui: &mut Ui, editor: &mut Editor, keymap: &Keymap) {
    for pair in Tool::ALL.chunks(2) {
        ui.horizontal(|ui| {
            for tool in pair {
                button(ui, editor, keymap, *tool);
            }
        });
    }
}

fn separator(ui: &mut Ui) {
    let size = vec2(CONTROL_HEIGHT, SEPARATOR_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let colour = theme::colors(ui.ctx()).border;
    let line = egui::Rect::from_center_size(rect.center(), vec2(rect.width() - 8.0, 1.0));
    ui.painter().rect_filled(line, 0, colour);
}

fn button(ui: &mut Ui, editor: &mut Editor, keymap: &Keymap, tool: Tool) {
    let shortcut = keymap.text(ui.ctx(), Command::Tool(tool));
    let button = Button::icon_only(tool_icon(tool), t(tool.label_key()))
        .large_icon()
        .selected(editor.tool() == tool);
    let button = match &shortcut {
        Some(shortcut) => button.shortcut(shortcut),
        None => button,
    };
    if ui.add(button).clicked() {
        editor.set_tool(tool);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_tool_has_its_own_icon() {
        let icons: HashSet<_> = Tool::ALL.into_iter().map(tool_icon).collect();
        assert_eq!(icons.len(), Tool::ALL.len());
    }

    #[test]
    fn the_groups_hold_every_tool_once_in_order() {
        assert_eq!(GROUPS.concat(), Tool::ALL);
    }
}
