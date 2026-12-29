// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Pictures of what each capture mode takes: the monitors, two windows, and the pointer where it decides.

use crate::icons::{self, Icon};
use crate::theme::{self, Colors, mix};
use egui::{
    Color32, CornerRadius, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2,
};
use ferroshot_app::mode::ModeChoice;

/// The drawing's own coordinates.
const VIEW: egui::Vec2 = vec2(140.0, 72.0);

/// Centres a lone screen in the drawing.
const ALONE_SHIFT: f32 = 23.0;

/// Draws the mode `width` points wide; `tone` marks what is taken (accent, or error when recording).
pub fn mode_diagram(
    ui: &mut Ui,
    mode: ModeChoice,
    monitors: usize,
    tone: Color32,
    width: f32,
) -> Response {
    let scale = width / VIEW.x;
    let (area, response) = ui.allocate_exact_size(VIEW * scale, Sense::hover());
    let colors = theme::colors(ui.ctx());
    let second = monitors > 1;
    let shift = if second { 0.0 } else { ALONE_SHIFT * scale };
    let draw = Canvas {
        ui,
        origin: area.min + vec2(shift, 0.0),
        scale,
        tone,
        tint: mix(colors.panel, tone, 0.28),
        colors,
    };
    draw.monitors(mode, second);
    draw.details(mode);
    response
}

struct Canvas<'a> {
    ui: &'a Ui,
    origin: Pos2,
    scale: f32,
    tone: Color32,
    tint: Color32,
    colors: Colors,
}

impl Canvas<'_> {
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(
            self.origin + vec2(x, y) * self.scale,
            vec2(w, h) * self.scale,
        )
    }

    fn area(&self, rect: Rect, taken: bool, radius: u8) {
        let (fill, stroke) = if taken {
            (self.tint, Stroke::new(2.0, self.tone))
        } else {
            (self.colors.panel, Stroke::new(1.0, self.colors.control))
        };
        self.ui.painter().rect(
            rect,
            CornerRadius::same(radius),
            fill,
            stroke,
            StrokeKind::Middle,
        );
    }

    fn monitors(&self, mode: ModeChoice, second: bool) {
        let full = mode == ModeChoice::FullScreen;
        let main = full || mode == ModeChoice::CurrentMonitor;
        self.area(self.rect(4.0, 6.0, 86.0, 58.0), main, 4);
        if second {
            self.area(self.rect(98.0, 22.0, 38.0, 32.0), full, 3);
        }
        if main {
            return;
        }
        let under_cursor = mode == ModeChoice::WindowUnderCursor;
        self.area(self.rect(14.0, 16.0, 40.0, 28.0), under_cursor, 2);
        let active = mode == ModeChoice::ActiveWindow;
        self.area(self.rect(36.0, 28.0, 42.0, 28.0), active, 2);
    }

    fn details(&self, mode: ModeChoice) {
        match mode {
            ModeChoice::CurrentMonitor => self.pointer(42.0, 28.0),
            ModeChoice::WindowUnderCursor => self.pointer(20.0, 22.0),
            ModeChoice::Region => self.selection(),
            ModeChoice::FullScreen | ModeChoice::ActiveWindow => {}
        }
    }

    fn pointer(&self, x: f32, y: f32) {
        let size = 17.0 * self.scale;
        let at = self.rect(x, y, 17.0, 17.0);
        icons::image(self.ui.ctx(), Icon::SELECT, size)
            .tint(self.tone)
            .paint_at(self.ui, at);
    }

    fn selection(&self) {
        let rect = self.rect(26.0, 22.0, 44.0, 28.0);
        self.ui.painter().rect_filled(rect, 0, self.tint);
        let outline = [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
            rect.left_top(),
        ];
        let stroke = Stroke::new(2.0, self.tone);
        let dash = 4.0 * self.scale;
        let dashes = Shape::dashed_line(&outline, stroke, dash, dash * 0.75);
        self.ui.painter().extend(dashes);
        for corner in [
            pos2(26.0, 22.0),
            pos2(70.0, 22.0),
            pos2(26.0, 50.0),
            pos2(70.0, 50.0),
        ] {
            let handle = self.rect(corner.x - 3.0, corner.y - 3.0, 6.0, 6.0);
            self.ui.painter().rect_filled(handle, 0, self.tone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;

    #[test]
    fn every_mode_has_a_picture() {
        Harness::new_ui(|ui| {
            for mode in ModeChoice::ALL {
                let drawn = mode_diagram(ui, mode, 2, Color32::RED, VIEW.x);
                assert_eq!(drawn.rect.size(), VIEW);
            }
        });
    }
}
