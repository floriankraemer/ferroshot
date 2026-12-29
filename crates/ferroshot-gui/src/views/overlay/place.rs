// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Where the floating pieces of the overlay go: the first spot that is on screen and free.

use egui::{Pos2, Rect, Vec2, pos2};

/// The first of `spots` where `size` is inside `bounds` and clear of `taken`; else the first one,
/// pushed back into `bounds`.
pub fn first_free(spots: &[Pos2], size: Vec2, bounds: Rect, taken: &[Rect]) -> Pos2 {
    let free = |spot: &&Pos2| {
        let area = Rect::from_min_size(**spot, size);
        bounds.contains_rect(area) && !taken.iter().any(|t| t.intersects(area))
    };
    spots.iter().find(free).copied().unwrap_or_else(|| {
        let x = keep(spots[0].x, size.x, bounds.min.x, bounds.max.x);
        let y = keep(spots[0].y, size.y, bounds.min.y, bounds.max.y);
        pos2(x, y)
    })
}

/// `start` moved as little as needed for `extent` to fit between `min` and `max`.
pub fn keep(start: f32, extent: f32, min: f32, max: f32) -> f32 {
    start.clamp(min, (max - extent).max(min))
}
