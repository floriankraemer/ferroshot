// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Resolves what to record into capture items and the area of them that goes into the video.

use super::fail::Context;
use crate::desktop::layout_changed;
use crate::{RecordError, Rect, Result, Target};
use std::time::{Duration, Instant};
use windows::Graphics::Capture::GraphicsCaptureItem;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOT, GetAncestor, GetCursorPos, GetForegroundWindow, GetShellWindow, IsWindow,
    WindowFromPoint,
};
use windows::core::{BOOL, factory};

/// How often a recording of all monitors looks whether they are still where they were.
const LAYOUT_INTERVAL: Duration = Duration::from_secs(1);

/// The monitors a recording of all of them started with.
pub(super) struct Layout {
    areas: Vec<Rect>,
    checked: Instant,
}

impl Layout {
    fn new(monitors: &[(HMONITOR, Rect)]) -> Self {
        Self {
            areas: areas(monitors),
            checked: Instant::now(),
        }
    }

    /// Looks once per [`LAYOUT_INTERVAL`].
    pub fn changed(&mut self) -> bool {
        if self.checked.elapsed() < LAYOUT_INTERVAL {
            return false;
        }
        self.checked = Instant::now();
        // A failed listing proves nothing.
        monitors().is_ok_and(|now| layout_changed(&self.areas, &areas(&now)))
    }
}

fn areas(monitors: &[(HMONITOR, Rect)]) -> Vec<Rect> {
    monitors.iter().map(|&(_, area)| area).collect()
}

pub(super) struct Source {
    /// More than one only for several monitors.
    pub parts: Vec<Part>,
    /// Size of the desktop when there are several parts.
    pub desktop: Option<(u32, u32)>,
    /// Set when a window is recorded.
    pub window: Option<HWND>,
    /// Top-left corner of the captured item or desktop in virtual desktop pixels.
    pub origin: (i32, i32),
    /// The recorded part of the item, relative to its origin; `None` is all of it.
    pub crop: Option<Rect>,
    pub scale: f32,
    /// Set when all monitors are recorded.
    pub layout: Option<Layout>,
}

pub(super) struct Part {
    pub item: GraphicsCaptureItem,
    /// Where the item is, relative to the origin of the source.
    pub at: (u32, u32),
}

pub(super) fn resolve(target: Target) -> Result<Source> {
    match target {
        Target::AllMonitors => every_monitor(&monitors()?),
        Target::Monitor(id) => {
            let (monitor, area) = monitors()?
                .into_iter()
                .find(|(monitor, _)| monitor.0 as usize as u32 == id)
                .ok_or_else(|| RecordError::Unsupported("this monitor is not connected".into()))?;
            monitor_source(monitor, area, None)
        }
        Target::Region(region) => region_source(region),
        Target::CurrentMonitor => {
            // SAFETY: any point is accepted.
            let monitor = unsafe { MonitorFromPoint(pointer(), MONITOR_DEFAULTTOPRIMARY) };
            let (monitor, area) = with_area(monitor)
                .ok_or_else(|| RecordError::Backend("cannot find the current monitor".into()))?;
            monitor_source(monitor, area, None)
        }
        // SAFETY: no preconditions.
        Target::ActiveWindow => window_source(unsafe { GetForegroundWindow() }),
        Target::WindowUnderCursor => window_source(window_under_cursor()),
    }
}

fn every_monitor(monitors: &[(HMONITOR, Rect)]) -> Result<Source> {
    // The primary monitor is the one at the origin of the desktop.
    let primary = monitors.iter().find(|(_, m)| (m.x, m.y) == (0, 0));
    let &(primary, area) = primary
        .or(monitors.first())
        .ok_or_else(|| RecordError::Backend("there is no monitor".into()))?;
    let source = Source {
        layout: Some(Layout::new(monitors)),
        ..monitor_source(primary, area, None)?
    };
    if monitors.len() == 1 {
        return Ok(source);
    }
    let bounds = monitors
        .iter()
        .fold(Rect::default(), |all, (_, area)| all.union(area));
    let interop = interop()?;
    let part = |&(monitor, area): &(HMONITOR, Rect)| {
        Ok(Part {
            item: monitor_item(&interop, monitor)?,
            at: ((area.x - bounds.x) as u32, (area.y - bounds.y) as u32),
        })
    };
    Ok(Source {
        parts: monitors.iter().map(part).collect::<Result<_>>()?,
        desktop: Some((bounds.w, bounds.h)),
        origin: (bounds.x, bounds.y),
        ..source
    })
}

fn monitor_item(
    interop: &IGraphicsCaptureItemInterop,
    monitor: HMONITOR,
) -> Result<GraphicsCaptureItem> {
    // SAFETY: `monitor` comes from the enumeration below.
    unsafe { interop.CreateForMonitor(monitor) }.during("capture the monitor")
}

fn region_source(region: Rect) -> Result<Source> {
    let (monitor, area) = monitors()?
        .into_iter()
        .find(|(_, area)| area.intersect(&region) == Some(region))
        .ok_or(RecordError::RegionSpansMonitors)?;
    let crop = Rect::new(region.x - area.x, region.y - area.y, region.w, region.h);
    monitor_source(monitor, area, Some(crop))
}

fn monitor_source(monitor: HMONITOR, area: Rect, crop: Option<Rect>) -> Result<Source> {
    let item = monitor_item(&interop()?, monitor)?;
    Ok(Source {
        parts: vec![Part { item, at: (0, 0) }],
        desktop: None,
        window: None,
        origin: (area.x, area.y),
        crop,
        scale: scale_of(monitor),
        layout: None,
    })
}

/// The corner of the primary monitor when the system does not tell, as on the lock screen.
fn pointer() -> POINT {
    let mut at = POINT::default();
    // SAFETY: `at` is a valid out pointer.
    let _ = unsafe { GetCursorPos(&mut at) };
    at
}

fn window_under_cursor() -> HWND {
    // SAFETY: any point and any handle are accepted. The hit is a control inside the window.
    unsafe { GetAncestor(WindowFromPoint(pointer()), GA_ROOT) }
}

fn window_source(window: HWND) -> Result<Source> {
    // The desktop counts as a window that covers every monitor.
    // SAFETY: no preconditions.
    if window.is_invalid() || window == unsafe { GetShellWindow() } {
        return Err(RecordError::NoWindow);
    }
    let interop = interop()?;
    // SAFETY: a stale window handle makes the call fail.
    let item = unsafe { interop.CreateForWindow(window) }.during("capture the window")?;
    // SAFETY: any handle is accepted.
    let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
    Ok(Source {
        parts: vec![Part { item, at: (0, 0) }],
        desktop: None,
        window: Some(window),
        origin: window_origin(window).unwrap_or_default(),
        crop: None,
        scale: scale_of(monitor),
        layout: None,
    })
}

/// The corner of the visible window frame, which is what a window capture starts at.
pub(super) fn window_origin(window: HWND) -> Option<(i32, i32)> {
    let mut bounds = RECT::default();
    // SAFETY: the attribute writes one RECT.
    unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut bounds).cast(),
            size_of::<RECT>() as u32,
        )
    }
    .ok()?;
    Some((bounds.left, bounds.top))
}

pub(super) fn window_exists(window: HWND) -> bool {
    // SAFETY: any handle is accepted.
    unsafe { IsWindow(Some(window)) }.as_bool()
}

fn interop() -> Result<IGraphicsCaptureItemInterop> {
    factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>().during("use screen capture")
}

fn scale_of(monitor: HMONITOR) -> f32 {
    let (mut x, mut y) = (96, 96);
    // SAFETY: both out values are valid. A failure leaves the default of 100 percent.
    let _ = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) };
    x as f32 / 96.0
}

fn monitors() -> Result<Vec<(HMONITOR, Rect)>> {
    let mut found: Vec<HMONITOR> = Vec::new();
    // SAFETY: `found` outlives the synchronous enumeration that fills it.
    let listed = unsafe {
        EnumDisplayMonitors(None, None, Some(collect), LPARAM((&raw mut found) as isize))
    };
    if !listed.as_bool() {
        return Err(RecordError::Backend("cannot list the monitors".into()));
    }
    Ok(found.into_iter().filter_map(with_area).collect())
}

fn with_area(monitor: HMONITOR) -> Option<(HMONITOR, Rect)> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    // SAFETY: `info` has its size set.
    unsafe { GetMonitorInfoW(monitor, &mut info) }
        .as_bool()
        .then(|| {
            let r = info.rcMonitor;
            let area = Rect::new(
                r.left,
                r.top,
                (r.right - r.left) as u32,
                (r.bottom - r.top) as u32,
            );
            (monitor, area)
        })
}

unsafe extern "system" fn collect(
    monitor: HMONITOR,
    _dc: HDC,
    _area: *mut RECT,
    found: LPARAM,
) -> BOOL {
    // SAFETY: `found` is the vector passed to EnumDisplayMonitors.
    let found = unsafe { &mut *(found.0 as *mut Vec<HMONITOR>) };
    found.push(monitor);
    true.into()
}
