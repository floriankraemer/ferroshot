//! A round colour choice.

use super::{focus_ring, tooltip};
use crate::icons::{self, Icon};
use crate::theme::{self, contrast};
use egui::{Color32, Rect, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, vec2};

const SIZE: f32 = 24.0;
const MARK_PT: f32 = 14.0;

/// `fill` is `None` for the custom colour entry that has not been used: it shows a palette.
pub fn swatch(ui: &mut Ui, fill: Option<Color32>, name: &str, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(SIZE, SIZE), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, name));
    let colors = theme::colors(ui.ctx());
    let shown = fill.unwrap_or(colors.panel);
    let painter = ui.painter();
    painter.circle(
        rect.center(),
        SIZE / 2.0 - 0.5,
        shown,
        Stroke::new(1.0, colors.control),
    );
    if selected {
        painter.circle_stroke(
            rect.center(),
            SIZE / 2.0 + 3.0,
            Stroke::new(2.0, colors.accent),
        );
    }
    let mark = match fill {
        None => Some(Icon::Palette),
        Some(_) => selected.then_some(Icon::Apply),
    };
    if let Some(mark) = mark {
        let ink = if contrast(shown, Color32::BLACK) > 5.0 {
            Color32::BLACK
        } else {
            Color32::WHITE
        };
        icons::image(ui.ctx(), mark, MARK_PT).tint(ink).paint_at(
            ui,
            Rect::from_center_size(rect.center(), Vec2::splat(MARK_PT)),
        );
    }
    focus_ring(ui, &response, 12);
    tooltip(response, name, None)
}
