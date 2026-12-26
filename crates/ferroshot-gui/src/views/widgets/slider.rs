//! A value picked on a track, with the number beside it.

use crate::theme;
use egui::style::HandleShape;
use egui::{Label, Response, Slider, Stroke, Ui, WidgetInfo, vec2};
use std::ops::RangeInclusive;

const VALUE_WIDTH: f32 = 24.0;
const HEIGHT: f32 = 20.0;

/// Whole steps only. `name` is what the value sets; show it as a label beside the slider.
pub fn slider(
    ui: &mut Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    width: f32,
    name: &str,
) -> Response {
    ui.horizontal(|ui| {
        let colors = theme::colors(ui.ctx());
        ui.spacing_mut().slider_width = width;
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.bg_fill = colors.control;
        visuals.selection.bg_fill = colors.accent;
        let widgets = &mut visuals.widgets;
        for handle in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            handle.fg_stroke = Stroke::new(2.0, colors.accent);
        }
        let track = Slider::new(value, range)
            .show_value(false)
            .trailing_fill(true)
            .handle_shape(HandleShape::Circle)
            .step_by(1.0);
        let response = ui.add(track);
        let enabled = ui.is_enabled();
        let shown = value.round();
        response.widget_info(|| WidgetInfo::slider(enabled, f64::from(shown), name));
        ui.add_sized(vec2(VALUE_WIDTH, HEIGHT), Label::new(shown.to_string()));
        response
    })
    .inner
}
