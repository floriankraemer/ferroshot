// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Where the pressed keys sit, picked on a small map of the screen.

use super::rows::Row;
use crate::theme::{self, CONTROL_RADIUS};
use egui::{CornerRadius, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};
use ferroshot_app::i18n::t;
use ferroshot_core::settings::recording::Anchor;

const SIZE: [f32; 2] = [36.0, 24.0];
const GAP: f32 = 4.0;
const MARK: [f32; 2] = [12.0, 4.0];
const PLACES: [(Anchor, &str); 6] = [
    (Anchor::TopLeft, "record.settings.top_left"),
    (Anchor::TopCentre, "record.settings.top_centre"),
    (Anchor::TopRight, "record.settings.top_right"),
    (Anchor::BottomLeft, "record.settings.bottom_left"),
    (Anchor::BottomCentre, "record.settings.bottom_centre"),
    (Anchor::BottomRight, "record.settings.bottom_right"),
];

/// The name of the picked place is the help of the row.
pub fn anchor_row(ui: &mut Ui, row: Row, anchor: &mut Anchor) {
    let chosen = PLACES.iter().find(|(place, _)| place == anchor);
    let size = vec2(3.0 * SIZE[0] + 2.0 * GAP, 2.0 * SIZE[1] + GAP);
    row.help(chosen.map(|(_, key)| t(key)))
        .show(ui, size.x, |ui, _| {
            ui.allocate_ui(size, |ui| grid(ui, anchor));
        });
}

fn grid(ui: &mut Ui, anchor: &mut Anchor) {
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    ui.vertical(|ui| {
        for places in PLACES.chunks(3) {
            ui.horizontal(|ui| line(ui, anchor, places));
        }
    });
}

fn line(ui: &mut Ui, anchor: &mut Anchor, places: &[(Anchor, &'static str)]) {
    for (place, key) in places {
        if button(ui, anchor == place, t(key)).clicked() {
            *anchor = *place;
        }
    }
}

fn button(ui: &mut Ui, selected: bool, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(SIZE.into(), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, name));
    let colors = theme::colors(ui.ctx());
    let (fill, edge, mark) = if selected {
        (colors.selected_bg, colors.accent, colors.selected_text)
    } else {
        (colors.panel, colors.control, colors.control)
    };
    let width = if response.has_focus() { 2.0 } else { 1.0 };
    let radius = CornerRadius::same(CONTROL_RADIUS - 2);
    let stroke = Stroke::new(width, edge);
    ui.painter()
        .rect(rect, radius, fill, stroke, StrokeKind::Inside);
    let bar = Rect::from_center_size(rect.center(), MARK.into());
    ui.painter().rect_filled(bar, CornerRadius::same(2), mark);
    response.on_hover_text(name)
}
