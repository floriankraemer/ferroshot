// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Which monitor "Current monitor" means, and how many there are.

use crate::clock::Clock;
use ferroshot_core::capture::region::current_monitor;
use ferroshot_core::capture::scaling::{desktop_factor, scale_rect};
use ferroshot_core::capture::{CaptureBackend, CaptureMode};
use ferroshot_core::geometry::{Monitor, Rect};
use std::cell::Cell;
use std::time::Duration;

/// Monitors are plugged in rarely, while a view may ask in every frame.
const COUNT_LIFETIME: Duration = Duration::from_secs(2);

/// Where the main window is, in the pixels its toolkit uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowArea {
    pub rect: Rect,
    /// Pixels per logical point on the monitor the window is on.
    pub scale: f32,
}

impl WindowArea {
    /// macOS places windows and monitors in logical points. The toolkit turns them into pixels with the
    /// scale of the window's monitor, the capture backend with the largest scale of all monitors.
    fn on_desktop(self, monitors: &[Monitor], logical_points: bool) -> Rect {
        if !logical_points {
            return self.rect;
        }
        let scales: Vec<f32> = monitors.iter().map(|m| m.scale).collect();
        scale_rect(self.rect, desktop_factor(&scales) / self.scale)
    }
}

/// The monitor that shows the largest part of `window`.
fn host(monitors: &[Monitor], window: Rect) -> Option<&Monitor> {
    let shown = |m: &Monitor| {
        let part = m.rect.intersect(&window)?;
        Some(u64::from(part.w) * u64::from(part.h))
    };
    let visible = monitors.iter().filter_map(|m| Some((shown(m)?, m)));
    visible.max_by_key(|(area, _)| *area).map(|(_, m)| m)
}

/// Pins the current monitor down, so that a pointer moved during the delay does not change it: the
/// monitor `window` is on, else the one under the pointer. Other modes stay as they are.
pub(crate) fn resolve(
    mode: CaptureMode,
    window: Option<WindowArea>,
    backend: &dyn CaptureBackend,
) -> CaptureMode {
    if mode != CaptureMode::CurrentMonitor {
        return mode;
    }
    // Wayland hides the pointer, and there listing the monitors would take a screenshot.
    let Some(pointer) = backend.pointer() else {
        return mode;
    };
    let Ok(monitors) = backend.monitors() else {
        return mode;
    };
    window
        .map(|w| w.on_desktop(&monitors, cfg!(target_os = "macos")))
        .and_then(|rect| host(&monitors, rect))
        .or_else(|| current_monitor(&monitors, Some(pointer)).ok())
        .map_or(mode, |monitor| CaptureMode::Monitor(monitor.id))
}

/// The number of monitors, asked of the system again only after a while.
#[derive(Default)]
pub(crate) struct MonitorCount(Cell<Option<(Duration, Option<usize>)>>);

impl MonitorCount {
    pub fn get(&self, backend: &dyn CaptureBackend, clock: &dyn Clock) -> Option<usize> {
        let now = clock.now();
        if let Some((asked, count)) = self.0.get()
            && now.saturating_sub(asked) < COUNT_LIFETIME
        {
            return count;
        }
        let count = backend.monitor_count();
        self.0.set(Some((now, count)));
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::ManualClock;
    use ferroshot_core::capture::sys::mock::MockBackend;
    use ferroshot_core::capture::{Capture, CaptureError, CaptureOptions};
    use ferroshot_core::geometry::Point;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn monitor(id: u32, rect: Rect, scale: f32) -> Monitor {
        Monitor {
            id,
            name: format!("M{id}"),
            rect,
            scale,
            primary: id == 1,
        }
    }

    /// Monitor 2 is left of monitor 1; the pointer is on monitor 1.
    fn two() -> MockBackend {
        let monitors = vec![
            monitor(1, Rect::new(0, 0, 1920, 1080), 1.0),
            monitor(2, Rect::new(-1280, 0, 1280, 1024), 1.0),
        ];
        MockBackend::new(monitors, Some(Point { x: 5, y: 5 }))
    }

    fn window(x: i32, w: u32) -> Option<WindowArea> {
        let rect = Rect::new(x, 100, w, 500);
        Some(WindowArea { rect, scale: 1.0 })
    }

    fn current(window: Option<WindowArea>) -> CaptureMode {
        resolve(CaptureMode::CurrentMonitor, window, &two())
    }

    #[test]
    fn the_monitor_with_most_of_the_window_wins_over_the_pointer() {
        assert_eq!(current(window(-1000, 800)), CaptureMode::Monitor(2));
        assert_eq!(current(window(-500, 800)), CaptureMode::Monitor(2));
        assert_eq!(current(window(-300, 800)), CaptureMode::Monitor(1));
    }

    #[test]
    fn without_a_visible_window_the_pointer_decides() {
        assert_eq!(current(None), CaptureMode::Monitor(1));
        assert_eq!(current(window(9000, 800)), CaptureMode::Monitor(1));
    }

    #[test]
    fn other_modes_are_left_alone() {
        let mode = resolve(CaptureMode::FullScreen, window(-1000, 800), &two());
        assert_eq!(mode, CaptureMode::FullScreen);
    }

    #[test]
    fn logical_points_are_brought_to_the_scale_of_the_desktop() {
        let monitors = [
            monitor(1, Rect::new(0, 0, 3024, 1964), 2.0),
            monitor(2, Rect::new(3024, 0, 3840, 2160), 1.0),
        ];
        let window = WindowArea {
            rect: Rect::new(1600, 50, 800, 600),
            scale: 1.0,
        };
        let on_desktop = window.on_desktop(&monitors, true);
        assert_eq!(on_desktop, Rect::new(3200, 100, 1600, 1200));
        assert_eq!(window.on_desktop(&monitors, false), window.rect);
    }

    /// Like Wayland: no pointer, and listing the monitors would bother the user.
    #[derive(Default)]
    struct Secretive(AtomicUsize);

    impl CaptureBackend for Secretive {
        fn monitors(&self) -> Result<Vec<Monitor>, CaptureError> {
            panic!("listing the monitors takes a screenshot");
        }

        fn capture(&self, _: &CaptureMode, _: &CaptureOptions) -> Result<Capture, CaptureError> {
            Err(CaptureError::Unsupported)
        }

        fn pointer(&self) -> Option<Point> {
            None
        }

        fn monitor_count(&self) -> Option<usize> {
            Some(self.0.fetch_add(1, Ordering::Relaxed))
        }
    }

    #[test]
    fn a_session_that_hides_the_pointer_is_not_asked_for_its_monitors() {
        let mode = resolve(
            CaptureMode::CurrentMonitor,
            window(0, 800),
            &Secretive::default(),
        );
        assert_eq!(mode, CaptureMode::CurrentMonitor);
    }

    #[test]
    fn the_count_is_asked_for_again_only_after_a_while() {
        let (backend, clock) = (Secretive::default(), ManualClock::default());
        let count = MonitorCount::default();
        assert_eq!(count.get(&backend, &clock), Some(0));
        clock.advance_ms(1999);
        assert_eq!(count.get(&backend, &clock), Some(0));
        clock.advance_ms(1);
        assert_eq!(count.get(&backend, &clock), Some(1));
    }
}
