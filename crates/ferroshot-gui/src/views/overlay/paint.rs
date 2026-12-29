// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The selection on one overlay window: dimmed surroundings, frame, brackets, handles and the
//! size badge.

use super::geometry;
use super::place::{first_free, keep};
use crate::theme::{self, Colors};
use crate::views::selection;
use crate::views::widgets::corner_brackets;
use egui::{
    Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use ferroshot_app::i18n::tr;
use ferroshot_app::region::Handle;
use ferroshot_core::geometry::Rect as PixelRect;

const BADGE_GAP: f32 = 6.0;
const BADGE_PAD: Vec2 = vec2(8.0, 2.0);
const BRACKET_ARM: f32 = 22.0;
const BRACKET_OUT: f32 = 3.0;
const BRACKET_BEND: f32 = 1.0;
const SHADE: Color32 = Color32::from_black_alpha(150);
/// The corners are marked by the brackets.
const EDGE_HANDLES: [Handle; 4] = [Handle::North, Handle::East, Handle::South, Handle::West];

/// Where the size badge of `selection` goes: above its top-left corner, inside it when there is no
/// room above, and below the hint bar when that is in the way.
pub fn badge_origin(selection: Rect, size: Vec2, bounds: Rect, hint: Rect) -> Pos2 {
    let x = keep(selection.min.x, size.x, bounds.min.x, bounds.max.x);
    let spots = [
        selection.min.y - BADGE_GAP - size.y,
        selection.min.y + BADGE_GAP,
        hint.max.y + BADGE_GAP,
    ]
    .map(|y| pos2(x, y));
    first_free(&spots, size, bounds, &[hint])
}

pub struct Scene<'a> {
    pub painter: &'a Painter,
    pub bounds: Rect,
    pub monitor: PixelRect,
    pub pixels_per_point: f32,
    pub tone: Color32,
}

impl Scene<'_> {
    pub fn area(&self, region: &PixelRect) -> Rect {
        geometry::rect_to_window(&self.monitor, region, self.pixels_per_point)
            .translate(self.bounds.min.to_vec2())
    }

    pub fn paint(&self, region: Option<PixelRect>) {
        let region = region.filter(|r| !r.is_empty());
        let area = region.map(|r| self.area(&r));
        selection::paint_dim(self.painter, self.bounds, area);
        let (Some(area), Some(region)) = (area, region) else {
            return;
        };
        self.painter
            .rect_stroke(area, 0.0, Stroke::new(3.0, SHADE), StrokeKind::Outside);
        selection::paint_frame(self.painter, area, self.tone);
        let arm = BRACKET_ARM.min(area.width().min(area.height()) / 2.0);
        let around = area.expand(BRACKET_OUT);
        corner_brackets(self.painter, around, self.tone, arm, BRACKET_BEND);
        let centers = EDGE_HANDLES.map(|h| {
            let at = h.position(&region);
            geometry::to_window(&self.monitor, at, self.pixels_per_point)
                + self.bounds.min.to_vec2()
        });
        selection::paint_handles(self.painter, centers, self.tone);
    }
}

/// The size of the selection in pixels, laid out and placed before it is painted.
pub struct Badge {
    pub rect: Rect,
    text: std::sync::Arc<egui::Galley>,
}

impl Badge {
    pub fn lay_out(painter: &Painter, region: &PixelRect) -> Self {
        let (w, h) = (region.w.to_string(), region.h.to_string());
        let text = tr("region.size", &[("w", &w), ("h", &h)]);
        let colors = theme::colors(painter.ctx());
        let text = painter.layout_no_wrap(text, FontId::proportional(14.0), colors.text);
        let rect = Rect::from_min_size(Pos2::ZERO, text.size() + 2.0 * BADGE_PAD);
        Self { rect, text }
    }

    pub fn placed(mut self, selection: Rect, bounds: Rect, hint: Rect) -> Self {
        let origin = badge_origin(selection, self.rect.size(), bounds, hint);
        self.rect = Rect::from_min_size(origin, self.rect.size());
        self
    }

    pub fn paint(self, painter: &Painter, colors: &Colors) {
        painter.rect(
            self.rect,
            CornerRadius::same(4),
            colors.panel,
            Stroke::new(1.0, colors.control),
            StrokeKind::Inside,
        );
        painter.galley(self.rect.min + BADGE_PAD, self.text, colors.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(500.0, 300.0));
    const SIZE: Vec2 = vec2(80.0, 20.0);

    fn badge(area: Rect) -> Pos2 {
        badge_origin(area, SIZE, BOUNDS, Rect::NOTHING)
    }

    #[test]
    fn the_badge_sits_above_the_selection() {
        let area = Rect::from_min_max(pos2(100.0, 100.0), pos2(200.0, 200.0));
        assert_eq!(badge(area), pos2(100.0, 74.0));
    }

    #[test]
    fn at_the_top_edge_the_badge_moves_inside_the_selection() {
        let area = Rect::from_min_max(pos2(100.0, 10.0), pos2(200.0, 200.0));
        assert_eq!(badge(area), pos2(100.0, 16.0));
    }

    #[test]
    fn the_badge_stays_inside_the_window_horizontally() {
        let area = Rect::from_min_max(pos2(480.0, 100.0), pos2(500.0, 200.0));
        assert_eq!(badge(area).x, 420.0);
    }

    #[test]
    fn the_badge_keeps_clear_of_the_hint_bar() {
        let hint = Rect::from_min_max(pos2(100.0, 12.0), pos2(400.0, 60.0));
        let area = Rect::from_min_max(pos2(150.0, 20.0), pos2(300.0, 200.0));
        let origin = badge_origin(area, SIZE, BOUNDS, hint);
        assert_eq!(origin, pos2(150.0, 66.0));
    }
}
