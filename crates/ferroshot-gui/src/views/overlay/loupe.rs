// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The magnifier next to the pointer: enlarged pixels, a crosshair on the pixel under the pointer,
//! its color and position.

use super::place::first_free;
use crate::theme::{self, Colors, SMALL_TEXT_SIZE};
use egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2,
    vec2,
};
use ferroshot_app::i18n::tr;
use ferroshot_app::region::RegionSelector;
use ferroshot_core::capture::Capture;
use ferroshot_core::geometry::Point;

/// Source pixels per side; odd so the pointer pixel is the center cell.
const SIDE: u32 = 15;
const CELL: f32 = 9.0;
const FOOTER: f32 = 44.0;
/// Far enough that the panel clears the size badge even with the pointer in a corner.
const GAP: f32 = 28.0;

pub fn panel_size() -> Vec2 {
    let grid = SIDE as f32 * CELL;
    vec2(grid, grid + FOOTER)
}

/// Top-left corner of the panel: diagonally below the pointer, else on another diagonal where it
/// stays inside `bounds` and covers nothing in `taken`.
pub fn panel_origin(pointer: Pos2, size: Vec2, bounds: Rect, taken: &[Rect]) -> Pos2 {
    let (near, far) = (
        pointer + Vec2::splat(GAP),
        pointer - Vec2::splat(GAP) - size,
    );
    let spots = [near, pos2(far.x, near.y), pos2(near.x, far.y), far];
    first_free(&spots, size, bounds, taken)
}

/// The panel's corners are round, so the two cells in them are too.
fn rounded_corner(col: u32, row: u32) -> CornerRadius {
    let top = |on| if on && row == 0 { theme::BOX_RADIUS } else { 0 };
    CornerRadius {
        nw: top(col == 0),
        ne: top(col == SIDE - 1),
        ..CornerRadius::ZERO
    }
}

pub fn hex(rgba: [u8; 4]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgba[0], rgba[1], rgba[2])
}

fn pixel_at(capture: &Capture, p: Point) -> Option<[u8; 4]> {
    let x = u32::try_from(i64::from(p.x) - i64::from(capture.origin.x)).ok()?;
    let y = u32::try_from(i64::from(p.y) - i64::from(capture.origin.y)).ok()?;
    capture.image.get_pixel_checked(x, y).map(|p| p.0)
}

pub struct Loupe<'a> {
    pub capture: &'a Capture,
    pub selector: &'a RegionSelector,
    pub bounds: Rect,
    pub tone: Color32,
    /// The controls it must not cover.
    pub taken: &'a [Rect],
}

impl Loupe<'_> {
    pub fn paint(&self, painter: &Painter, pointer_at: Pos2, cursor: Point) {
        let size = panel_size();
        let origin = panel_origin(pointer_at, size, self.bounds, self.taken);
        let panel = Rect::from_min_size(origin, size);
        let colors = theme::colors(painter.ctx());
        let radius = CornerRadius::same(theme::BOX_RADIUS);
        let shadow = painter.ctx().global_style().visuals.popup_shadow;
        painter.add(shadow.as_shape(panel, radius));
        painter.rect(
            panel,
            radius,
            colors.panel,
            Stroke::new(1.0, colors.control),
            StrokeKind::Outside,
        );
        let source = self.selector.magnifier_source(cursor, SIDE);
        self.pixels(painter, origin, &source);
        self.crosshair(painter, origin, cursor, source.x, source.y);
        self.footer(painter, panel, cursor, &colors);
    }

    fn pixels(&self, painter: &Painter, origin: Pos2, source: &ferroshot_core::geometry::Rect) {
        let cells = (0..source.h).flat_map(|row| (0..source.w).map(move |col| (col, row)));
        for (col, row) in cells {
            let at = Point {
                x: source.x + col as i32,
                y: source.y + row as i32,
            };
            let Some(rgba) = pixel_at(self.capture, at) else {
                continue;
            };
            let min = origin + vec2(col as f32, row as f32) * CELL;
            let cell = Rect::from_min_size(min, Vec2::splat(CELL));
            let color = Color32::from_rgb(rgba[0], rgba[1], rgba[2]);
            painter.rect_filled(cell, rounded_corner(col, row), color);
        }
    }

    fn crosshair(&self, painter: &Painter, origin: Pos2, cursor: Point, left: i32, top: i32) {
        let center = vec2((cursor.x - left) as f32, (cursor.y - top) as f32) * CELL;
        let cell = Rect::from_min_size(origin + center, Vec2::splat(CELL));
        let grid = Rect::from_min_size(origin, Vec2::splat(SIDE as f32 * CELL));
        let stroke = Stroke::new(1.0, self.tone);
        painter.line_segment(
            [
                pos2(grid.min.x, cell.center().y),
                pos2(grid.max.x, cell.center().y),
            ],
            stroke,
        );
        painter.line_segment(
            [
                pos2(cell.center().x, grid.min.y),
                pos2(cell.center().x, grid.max.y),
            ],
            stroke,
        );
        painter.rect_stroke(
            cell,
            0.0,
            Stroke::new(1.5, Color32::BLACK),
            StrokeKind::Outside,
        );
    }

    fn footer(&self, painter: &Painter, panel: Rect, cursor: Point, colors: &Colors) {
        let font = FontId::proportional(SMALL_TEXT_SIZE);
        let (x, y) = (cursor.x.to_string(), cursor.y.to_string());
        let place = tr("region.position", &[("x", &x), ("y", &y)]);
        let line = |row: f32| pos2(panel.center().x, panel.max.y - FOOTER + 8.0 + row * 16.0);
        painter.text(
            line(0.0),
            Align2::CENTER_TOP,
            place,
            font.clone(),
            colors.text,
        );
        let Some(rgba) = pixel_at(self.capture, cursor) else {
            return;
        };
        painter.text(line(1.0), Align2::CENTER_TOP, hex(rgba), font, colors.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferroshot_core::geometry::Rect as PixelRect;
    use image::{Rgba, RgbaImage};

    const BOUNDS: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 700.0));

    #[test]
    fn the_panel_sits_below_and_right_of_the_pointer() {
        let origin = panel_origin(pos2(100.0, 100.0), panel_size(), BOUNDS, &[]);
        assert_eq!(origin, pos2(128.0, 128.0));
    }

    #[test]
    fn the_panel_flips_to_stay_inside_the_window() {
        let size = panel_size();
        let origin = panel_origin(pos2(990.0, 690.0), size, BOUNDS, &[]);
        assert_eq!(origin, pos2(990.0 - 28.0 - size.x, 690.0 - 28.0 - size.y));
    }

    #[test]
    fn the_panel_moves_to_another_diagonal_rather_than_cover_a_control() {
        let bar = Rect::from_min_size(pos2(530.0, 330.0), vec2(200.0, 32.0));
        let size = panel_size();
        let origin = panel_origin(pos2(500.0, 300.0), size, BOUNDS, &[bar]);
        assert!(!Rect::from_min_size(origin, size).intersects(bar));
        assert_eq!(origin, pos2(500.0 - 28.0 - size.x, 328.0));
    }

    #[test]
    fn colors_are_shown_as_upper_case_hex() {
        assert_eq!(hex([255, 0, 171, 255]), "#FF00AB");
    }

    #[test]
    fn pixels_are_read_relative_to_the_capture_origin() {
        let mut image = RgbaImage::new(10, 10);
        image.put_pixel(2, 3, Rgba([9, 8, 7, 255]));
        let capture = Capture {
            image,
            origin: PixelRect::new(-100, 50, 10, 10),
            monitors: Vec::new(),
            title: None,
        };
        assert_eq!(
            pixel_at(&capture, Point { x: -98, y: 53 }),
            Some([9, 8, 7, 255])
        );
        assert_eq!(pixel_at(&capture, Point { x: -101, y: 53 }), None);
        assert_eq!(pixel_at(&capture, Point { x: -90, y: 53 }), None);
    }
}
