//! A value picked on a track, with the number beside it.

use super::focus_ring;
use crate::theme::{self, GAP};
use egui::emath::Numeric;
use egui::{
    Align, Color32, CornerRadius, Layout, Rect, Response, Slider, Stroke, TextStyle, Ui, Vec2,
    Widget, WidgetInfo, pos2, vec2,
};
use std::ops::RangeInclusive;

const VALUE_WIDTH: f32 = 44.0;
const COMPACT_VALUE_WIDTH: f32 = 20.0;
const HEIGHT: f32 = 20.0;
const TRACK: f32 = 4.0;
const RING: f32 = 2.0;

/// Whole steps only. `name` is what the value sets; show it as a label beside the slider.
/// The track is as wide as the ui's `slider_width` unless told otherwise.
#[must_use = "add it to a ui"]
pub struct ValueSlider<'a, N> {
    value: &'a mut N,
    range: RangeInclusive<N>,
    name: &'a str,
    width: Option<f32>,
    logarithmic: bool,
    value_room: f32,
    format: fn(f64) -> String,
}

impl<'a, N: Numeric> ValueSlider<'a, N> {
    pub fn new(value: &'a mut N, range: RangeInclusive<N>, name: &'a str) -> Self {
        Self {
            value,
            range,
            name,
            width: None,
            logarithmic: false,
            value_room: VALUE_WIDTH,
            format: |value| value.to_string(),
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Gives the small values as much of the track as the large ones.
    pub fn logarithmic(mut self) -> Self {
        self.logarithmic = true;
        self
    }

    /// Takes no more room for the number than it needs, for a crowded strip.
    pub fn compact(mut self) -> Self {
        self.value_room = COMPACT_VALUE_WIDTH;
        self
    }

    /// How the number beside the track reads.
    pub fn format(mut self, format: fn(f64) -> String) -> Self {
        self.format = format;
        self
    }

    /// What the track and the number take together.
    pub fn size(&self, ui: &Ui) -> Vec2 {
        vec2(self.track_width(ui) + GAP + self.value_width(ui), HEIGHT)
    }

    fn track_width(&self, ui: &Ui) -> f32 {
        self.width.unwrap_or(ui.spacing().slider_width)
    }

    /// Wide enough for either end of the range, so the track does not move while dragging.
    fn value_width(&self, ui: &Ui) -> f32 {
        let font = TextStyle::Body.resolve(ui.style());
        let ends = [self.range.start(), self.range.end()];
        ends.iter()
            .map(|end| {
                let text = (self.format)(end.to_f64());
                let galley = ui
                    .painter()
                    .layout_no_wrap(text, font.clone(), Color32::WHITE);
                galley.size().x.ceil()
            })
            .fold(self.value_room, f32::max)
    }

    fn track(&mut self, ui: &mut Ui) -> Response {
        let width = self.track_width(ui);
        let range = self.range.clone();
        let response = ui
            .scope(|ui| {
                hide_egui_slider(ui, width);
                let slider = Slider::new(self.value, range)
                    .show_value(false)
                    .logarithmic(self.logarithmic)
                    .step_by(1.0);
                ui.add(slider)
            })
            .inner;
        let enabled = ui.is_enabled();
        let value = self.value.to_f64();
        response.widget_info(|| WidgetInfo::slider(enabled, value, self.name));
        paint(ui, &response, self.fraction(value));
        response
    }

    /// Where on the track `value` sits; the same mapping egui uses for the pointer.
    fn fraction(&self, value: f64) -> f32 {
        let (min, max) = (self.range.start().to_f64(), self.range.end().to_f64());
        let scale = |v: f64| {
            if self.logarithmic {
                v.max(1.0).log10()
            } else {
                v
            }
        };
        let fraction = (scale(value) - scale(min)) / (scale(max) - scale(min));
        fraction.clamp(0.0, 1.0) as f32
    }
}

impl<N: Numeric> Widget for ValueSlider<'_, N> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let size = self.size(ui);
        let value_width = self.value_width(ui);
        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            let response = self.track(ui);
            let text = (self.format)(self.value.to_f64());
            let right = Layout::right_to_left(Align::Center);
            ui.allocate_ui_with_layout(vec2(value_width, HEIGHT), right, |ui| {
                ui.set_min_width(value_width);
                ui.label(text);
            });
            response
        })
        .inner
    }
}

/// egui keeps the pointer and keyboard handling; its own track and handle are painted over.
fn hide_egui_slider(ui: &mut Ui, width: f32) {
    let spacing = ui.spacing_mut();
    spacing.slider_width = width;
    spacing.slider_rail_height = 0.0;
    spacing.interact_size.y = HEIGHT;
    let visuals = ui.visuals_mut();
    visuals.selection.bg_fill = Color32::TRANSPARENT;
    let widgets = &mut visuals.widgets;
    for state in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        state.bg_fill = Color32::TRANSPARENT;
        state.fg_stroke = Stroke::NONE;
    }
}

fn paint(ui: &Ui, response: &Response, fraction: f32) {
    let colors = theme::colors(ui.ctx());
    let rect = response.rect;
    let radius = rect.height() / 2.5;
    let travel = rect.x_range().shrink(radius);
    let x = travel.min + (travel.max - travel.min) * fraction;
    let y = rect.center().y;
    let track = Rect::from_min_max(
        pos2(rect.left(), y - TRACK / 2.0),
        pos2(rect.right(), y + TRACK / 2.0),
    );
    let round = CornerRadius::same(2);
    let painter = ui.painter();
    painter.rect_filled(track, round, colors.control);
    let filled = Rect::from_min_max(track.min, pos2(x, track.max.y));
    painter.rect_filled(filled, round, colors.accent);
    let ring = Stroke::new(RING, colors.accent);
    painter.circle(pos2(x, y), radius - RING / 2.0, colors.panel, ring);
    focus_ring(ui, response, 8);
}
