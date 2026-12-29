// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The drop shadow of a window capture.
//!
//! A desktop shot already holds the system's shadow mixed with whatever lies behind the window, and some
//! systems report no shadow at all. So the window is cut out and gets a shadow of its own, the same on
//! every platform, on a transparent margin.

use super::Capture;
use crate::geometry::{Point, Rect};
use image::{Rgba, RgbaImage};

/// Sizes in pixels at monitor scale 1.
const BLUR: f32 = 24.0;
const DROP: f32 = 8.0;
const OPACITY: f32 = 0.45;

pub fn add(shot: Capture) -> Capture {
    let scale = scale_of(&shot);
    let (blur, drop) = (BLUR * scale, DROP * scale);
    let margin = (blur + drop).ceil() as u32;
    let (w, h) = shot.image.dimensions();
    let across = profile(w, margin, 0.0, blur);
    let down = profile(h, margin, drop, blur);
    let mut image = RgbaImage::from_fn(w + 2 * margin, h + 2 * margin, |x, y| {
        let alpha = across[x as usize] * down[y as usize] * OPACITY;
        Rgba([0, 0, 0, (alpha * 255.0).round() as u8])
    });
    image::imageops::replace(&mut image, &shot.image, margin.into(), margin.into());
    let (x, y) = (shot.origin.x, shot.origin.y);
    let origin = Rect::new(
        x.saturating_sub_unsigned(margin),
        y.saturating_sub_unsigned(margin),
        image.width(),
        image.height(),
    );
    Capture {
        image,
        origin,
        ..shot
    }
}

/// The scale of the monitor that shows the middle of the window.
fn scale_of(shot: &Capture) -> f32 {
    let area = shot.origin;
    let middle = Point {
        x: area.x.saturating_add_unsigned(area.w / 2),
        y: area.y.saturating_add_unsigned(area.h / 2),
    };
    let host = shot.monitors.iter().find(|m| m.rect.contains(middle));
    host.map_or(1.0, |m| m.scale)
}

/// How much of the shadow remains along one axis: a blurred rectangle is the product of its two profiles.
fn profile(len: u32, margin: u32, offset: f32, blur: f32) -> Vec<f32> {
    let start = margin as f32 + offset;
    let end = start + len as f32;
    (0..len + 2 * margin)
        .map(|i| {
            let at = i as f32 + 0.5;
            ramp((at - start) / blur) * ramp((end - at) / blur)
        })
        .collect()
}

/// Smooth step from 0 at -1 to 1 at 1.
fn ramp(distance: f32) -> f32 {
    let t = distance.midpoint(1.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Monitor;

    const WINDOW: Rgba<u8> = Rgba([200, 100, 50, 255]);

    fn window(scale: f32) -> Capture {
        Capture {
            image: RgbaImage::from_pixel(200, 100, WINDOW),
            origin: Rect::new(10, 20, 200, 100),
            monitors: vec![Monitor {
                id: 0,
                name: "MOCK-0".into(),
                rect: Rect::new(0, 0, 1280, 720),
                scale,
                primary: true,
            }],
            title: Some("Window".into()),
        }
    }

    #[test]
    fn the_window_is_unchanged_inside_a_margin() {
        let shot = add(window(1.0));
        assert_eq!(shot.origin, Rect::new(-22, -12, 264, 164));
        assert_eq!(shot.image.dimensions(), (264, 164));
        assert_eq!(*shot.image.get_pixel(32, 32), WINDOW);
        assert_eq!(*shot.image.get_pixel(231, 131), WINDOW);
        assert_eq!(shot.title.as_deref(), Some("Window"));
    }

    #[test]
    fn the_shadow_fades_out_and_falls_downwards() {
        let shot = add(window(1.0));
        let alpha = |x, y| shot.image.get_pixel(x, y).0[3];
        assert_eq!(alpha(0, 0), 0);
        assert_eq!(alpha(132, 163), 0);
        assert!(alpha(132, 132) > alpha(132, 145));
        assert!(alpha(132, 132) > alpha(132, 31));
        assert_eq!(alpha(31, 80), alpha(232, 80));
    }

    #[test]
    fn the_shadow_grows_with_the_monitor_scale() {
        assert_eq!(add(window(2.0)).image.dimensions(), (328, 228));
    }
}
