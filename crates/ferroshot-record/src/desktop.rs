// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Geometry of videos that show several monitors, or more pixels than an encoder takes. Pure code,
//! shared by the recorders.

use crate::Rect;

/// Hardware H.264 encoders take no longer side.
const MAXIMUM_SIDE: u32 = 4096;
/// The largest frame of H.264 level 5.2, the highest level players and hardware encoders commonly
/// know, in macroblocks of 16x16 pixels. Its limit of macroblocks per second is not enforced.
const MAXIMUM_MACROBLOCKS: u32 = 36_864;
/// Encoders take no shorter side.
pub const MINIMUM_SIDE: u32 = 64;

/// The size of a video of `width` x `height` pixels, and the factor it is scaled by: at most 1,
/// the same for both sides. The sides are even, as 4:2:0 video needs them, so an odd one loses a pixel.
pub fn encodable(width: u32, height: u32) -> (u32, u32, f32) {
    let (w, h) = (f64::from(width.max(1)), f64::from(height.max(1)));
    let by_side = f64::from(MAXIMUM_SIDE) / w.max(h);
    let by_area = (f64::from(MAXIMUM_MACROBLOCKS * 256) / (w * h)).sqrt();
    let mut zoom = by_side.min(by_area);
    if zoom >= 1.0 && fits_level(width & !1, height & !1) {
        return (width & !1, height & !1, 1.0);
    }
    zoom = zoom.min(1.0);
    let scaled = |side: f64, zoom: f64| ((side * zoom) as u32 & !1).max(MINIMUM_SIDE);
    // A partly used macroblock counts as a whole one, so the pixel count alone is not enough.
    while !fits_level(scaled(w, zoom), scaled(h, zoom)) {
        zoom -= 1.0 / w.max(h);
    }
    (scaled(w, zoom), scaled(h, zoom), zoom as f32)
}

fn fits_level(width: u32, height: u32) -> bool {
    width.div_ceil(16) * height.div_ceil(16) <= MAXIMUM_MACROBLOCKS
}

/// Whether monitors moved, appeared or disappeared. The order they are listed in does not matter.
pub fn layout_changed(start: &[Rect], now: &[Rect]) -> bool {
    start.len() != now.len() || !start.iter().all(|monitor| now.contains(monitor))
}

/// The parts of `bounds` that no monitor shows.
pub fn gaps(bounds: Rect, monitors: &[Rect]) -> Vec<Rect> {
    monitors.iter().fold(vec![bounds], |left, monitor| {
        left.into_iter()
            .flat_map(|part| without(part, monitor))
            .collect()
    })
}

/// What is left of `part`: above, below, left and right of `hole`.
fn without(part: Rect, hole: &Rect) -> Vec<Rect> {
    let Some(cut) = part.intersect(hole) else {
        return vec![part];
    };
    let above = (cut.y - part.y) as u32;
    let left = (cut.x - part.x) as u32;
    [
        Rect::new(part.x, part.y, part.w, above),
        Rect::new(part.x, cut.y + cut.h as i32, part.w, part.h - above - cut.h),
        Rect::new(part.x, cut.y, left, cut.h),
        Rect::new(cut.x + cut.w as i32, cut.y, part.w - left - cut.w, cut.h),
    ]
    .into_iter()
    .filter(|rect| !rect.is_empty())
    .collect()
}

/// Paints `areas` black in a picture of 4 bytes per pixel that is `width` pixels wide. The areas
/// have to lie inside the picture.
pub fn blacken(pixels: &mut [u8], width: u32, areas: &[Rect]) {
    for area in areas {
        let (left, length) = (area.x as usize * 4, area.w as usize * 4);
        let rows = pixels.chunks_exact_mut(width as usize * 4);
        for row in rows.skip(area.y as usize).take(area.h as usize) {
            row[left..left + length].fill(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_an_encoder_takes_is_not_scaled() {
        assert_eq!(encodable(3839, 2160), (3838, 2160, 1.0));
        assert_eq!(encodable(4096, 2304), (4096, 2304, 1.0));
        assert_eq!(encodable(0, 10), (0, 10, 1.0));
    }

    #[test]
    fn more_is_scaled_down_with_its_aspect_ratio() {
        assert_eq!(encodable(5120, 1440), (4096, 1152, 0.8));
        assert_eq!(encodable(5120, 2880), (4096, 2304, 0.8));
        // Two 4K monitors on top of each other: the area is the limit, not the side.
        let (width, height, zoom) = encodable(3840, 4320);
        assert!(fits_level(width, height) && height < MAXIMUM_SIDE);
        assert!((width as f32 - 3840.0 * zoom).abs() <= 2.0);
        assert!((height as f32 - 4320.0 * zoom).abs() <= 2.0);
        assert_eq!(encodable(20_000, 100), (4096, 64, 0.2048));
    }

    #[test]
    fn no_video_has_more_macroblocks_than_the_level_allows() {
        let fits = |width: u32, height: u32| width.div_ceil(16) * height.div_ceil(16) <= 36_864;
        for (width, height) in [(3840, 2160), (3840, 2400), (4096, 2304)] {
            assert_eq!(encodable(width, height), (width, height, 1.0));
        }
        // Partial macroblocks count as whole ones, also below the pixel limit.
        for (width, height) in [(3840, 4320), (3840, 2560), (3000, 3140), (5120, 2880)] {
            let (w, h, _) = encodable(width, height);
            assert!(fits(w, h), "{width}x{height} became {w}x{h}");
        }
    }

    #[test]
    fn monitors_side_by_side_leave_no_gap() {
        let monitors = [Rect::new(-1920, 0, 1920, 1080), Rect::new(0, 0, 1280, 1080)];
        assert!(gaps(Rect::new(-1920, 0, 3200, 1080), &monitors).is_empty());
    }

    #[test]
    fn the_space_beside_smaller_and_shifted_monitors_is_a_gap() {
        let bounds = Rect::new(-100, -20, 200, 100);
        let monitors = [Rect::new(-100, 0, 100, 80), Rect::new(0, -20, 100, 60)];
        let mut found = gaps(bounds, &monitors);
        found.sort_by_key(|r| r.x);
        assert_eq!(
            found,
            [Rect::new(-100, -20, 100, 20), Rect::new(0, 40, 100, 40)]
        );
    }

    #[test]
    fn a_gap_can_be_in_the_middle_of_a_part() {
        let found = gaps(Rect::new(0, 0, 30, 30), &[Rect::new(10, 10, 10, 10)]);
        let area: u32 = found.iter().map(|r| r.w * r.h).sum();
        assert_eq!(area, 900 - 100);
    }

    #[test]
    fn a_moved_added_or_removed_monitor_changes_the_layout() {
        let (left, right) = (Rect::new(-100, 0, 100, 80), Rect::new(0, 0, 100, 80));
        let start = [left, right];
        assert!(!layout_changed(&start, &[right, left]));
        assert!(layout_changed(&start, &[left, Rect::new(0, -20, 100, 80)]));
        assert!(layout_changed(&start, &[left]));
        assert!(layout_changed(&[left], &[left, right]));
    }

    #[test]
    fn only_the_given_areas_turn_black() {
        let mut pixels = vec![9_u8; 4 * 3 * 4];
        blacken(&mut pixels, 4, &[Rect::new(1, 1, 2, 2)]);
        let black: Vec<usize> = (0..12).filter(|i| pixels[i * 4..][..4] == [0; 4]).collect();
        assert_eq!(black, [5, 6, 9, 10]);
    }
}
