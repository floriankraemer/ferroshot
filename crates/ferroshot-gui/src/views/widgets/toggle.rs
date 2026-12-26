//! The on/off switch.

use super::focus_ring;
use crate::theme;
use egui::{CornerRadius, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};

const WIDTH: f32 = 36.0;
const HEIGHT: f32 = 20.0;
const KNOB_RADIUS: f32 = 6.0;
const KNOB_INSET: f32 = 10.0;

/// `name` is what the switch turns on; show it as a label beside the switch.
pub fn toggle(ui: &mut Ui, on: &mut bool, name: &str) -> Response {
    let (_, mut response) = ui.allocate_exact_size(vec2(WIDTH, HEIGHT), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let enabled = ui.is_enabled();
    let checked = *on;
    response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, checked, name));
    let colors = theme::colors(ui.ctx());
    let (fill, edge, knob) = if checked {
        (colors.accent, colors.accent, colors.on_accent)
    } else {
        (colors.hi, colors.control, colors.control)
    };
    let rect = response.rect;
    let radius = CornerRadius::same(10);
    ui.painter().rect(
        rect,
        radius,
        fill,
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );
    let x = if checked {
        rect.right() - KNOB_INSET
    } else {
        rect.left() + KNOB_INSET
    };
    ui.painter()
        .circle_filled(pos2(x, rect.center().y), KNOB_RADIUS, knob);
    focus_ring(ui, &response, 10);
    response
}
