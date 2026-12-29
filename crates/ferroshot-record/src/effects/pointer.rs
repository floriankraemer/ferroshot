// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The system pointer, drawn by the export of layer-mode recordings.

use super::sprite::Sprite;
use crate::{Point, PointerImage};
use std::sync::Arc;
use tiny_skia::{ColorU8, FilterQuality, Pixmap, PixmapPaint, Transform};

const CACHE: usize = 16;

#[derive(Debug, Default)]
pub struct PointerFx {
    current: Option<(Point, Arc<Pixmap>)>,
    /// Pointers alternate between few shapes; keeping them preserves the `Arc` identity.
    cache: Vec<(Arc<PointerImage>, Arc<Pixmap>)>,
}

impl PointerFx {
    /// An image whose buffer does not match its size is treated as a hidden pointer; project files
    /// are validated when read.
    pub fn set(&mut self, image: Option<Arc<PointerImage>>) {
        self.current = image.and_then(|image| {
            let pixmap = self.pixmap(&image)?;
            Some((image.hotspot, pixmap))
        });
    }

    fn pixmap(&mut self, image: &Arc<PointerImage>) -> Option<Arc<Pixmap>> {
        let known = self.cache.iter().find(|(known, _)| known == image);
        if let Some((_, pixmap)) = known {
            return Some(pixmap.clone());
        }
        let pixmap = Arc::new(premultiplied(image)?);
        if self.cache.len() == CACHE {
            self.cache.remove(0);
        }
        self.cache.push((image.clone(), pixmap.clone()));
        Some(pixmap)
    }

    pub fn sprite(&self, at: Point) -> Option<Sprite> {
        let (hotspot, image) = self.current.as_ref()?;
        Some(Sprite {
            x: at.x.saturating_sub(hotspot.x),
            y: at.y.saturating_sub(hotspot.y),
            image: image.clone(),
        })
    }
}

/// The pointer for a video that is `zoom` times as large as the screen.
pub fn scaled(image: Arc<PointerImage>, zoom: f32) -> Arc<PointerImage> {
    if zoom == 1.0 {
        return image;
    }
    resized(&image, zoom).map_or(image, Arc::new)
}

fn resized(image: &PointerImage, zoom: f32) -> Option<PointerImage> {
    let scale = |side: u32| ((side as f32 * zoom).round() as u32).max(1);
    let mut target = Pixmap::new(scale(image.width), scale(image.height))?;
    let paint = PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..PixmapPaint::default()
    };
    let transform = Transform::from_scale(zoom, zoom);
    let source = premultiplied(image)?;
    target.draw_pixmap(0, 0, source.as_ref(), &paint, transform, None);
    let straight = target.pixels().iter().flat_map(|pixel| {
        let color = pixel.demultiply();
        [color.red(), color.green(), color.blue(), color.alpha()]
    });
    let place = |at: i32| (at as f32 * zoom).round() as i32;
    Some(PointerImage {
        width: target.width(),
        height: target.height(),
        hotspot: Point {
            x: place(image.hotspot.x),
            y: place(image.hotspot.y),
        },
        rgba: straight.collect(),
    })
}

fn premultiplied(image: &PointerImage) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(image.width, image.height)?;
    if image.rgba.len() != pixmap.data().len() {
        return None;
    }
    let (source, _) = image.rgba.as_chunks::<4>();
    for (target, &[r, g, b, a]) in pixmap.pixels_mut().iter_mut().zip(source) {
        *target = ColorU8::from_rgba(r, g, b, a).premultiply();
    }
    Some(pixmap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scaled_pointer_keeps_its_colour_and_hotspot() {
        let image = PointerImage {
            width: 20,
            height: 10,
            hotspot: Point { x: 10, y: 4 },
            rgba: [200, 100, 50, 255].repeat(200),
        };
        let half = scaled(Arc::new(image), 0.5);
        assert_eq!((half.width, half.height), (10, 5));
        assert_eq!(half.hotspot, Point { x: 5, y: 2 });
        let center = (2 * 10 + 5) * 4;
        assert_eq!(half.rgba[center..][..4], [200, 100, 50, 255]);
    }
}
