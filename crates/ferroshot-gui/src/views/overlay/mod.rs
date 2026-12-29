// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The region overlay: one borderless, always-on-top window per monitor showing the dimmed desktop
//! snapshot. All windows share one `RegionSelector`; this module maps pointer and keys to it.

mod chrome;
mod geometry;
mod input;
mod loupe;
mod paint;
mod place;

use super::selection::handle_cursor;
use crate::action::Action;
use crate::theme;
use crate::views::tiles::{self, Tile};
use chrome::{ActionBar, Choice};
use egui::{
    Context, CursorIcon, Pos2, Rect, Sense, Stroke, TextureOptions, Ui, ViewportBuilder,
    ViewportCommand, ViewportId,
};
use ferroshot_app::i18n::t;
use ferroshot_app::region::RegionSelector;
use ferroshot_core::capture::Capture;
use ferroshot_core::geometry::{Monitor, Point, Rect as PixelRect};
use input::{Outcome, Snapshot};
use std::collections::{HashMap, HashSet};

/// Where the pixels of a capture live and which part of the desktop they cover.
type CaptureIdentity = (usize, PixelRect);

/// What the overlay keeps between frames: the textures of the desktop snapshot per monitor, which
/// windows were focused and the density egui reported for each. It belongs to one capture; it
/// starts over when it is shown a different one.
#[derive(Default)]
pub struct OverlayViewState {
    capture: Option<CaptureIdentity>,
    textures: HashMap<u32, Vec<Tile>>,
    focused: HashSet<u32>,
    native_scales: HashMap<u32, f32>,
    #[cfg(test)]
    bounds: HashMap<u32, Rect>,
}

impl OverlayViewState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets everything of the capture shown before. The app also starts a new state whenever
    /// the selection starts or ends, which covers a new capture that reuses the old pixel buffer.
    fn follow(&mut self, desktop: &Capture) {
        let identity = (desktop.image.as_raw().as_ptr() as usize, desktop.origin);
        if self.capture != Some(identity) {
            *self = Self {
                capture: Some(identity),
                ..Self::default()
            };
        }
    }

    fn tiles(&mut self, ctx: &Context, monitor: &Monitor, desktop: &Capture) -> &[Tile] {
        self.textures
            .entry(monitor.id)
            .or_insert_with(|| upload(ctx, monitor, desktop))
    }

    /// Focus is requested once per window; asking again would steal it back from the user.
    fn first_frame(&mut self, monitor: &Monitor) -> bool {
        self.focused.insert(monitor.id)
    }

    fn window_scale(&self, monitor: &Monitor) -> f32 {
        let native = self.native_scales.get(&monitor.id).copied();
        geometry::pixels_per_point(native, monitor.scale)
    }
}

/// The part of the snapshot on `monitor`, tiled to fit the GPU; tile areas are in image pixels.
fn upload(ctx: &Context, monitor: &Monitor, desktop: &Capture) -> Vec<Tile> {
    let Some(area) = monitor.rect.intersect(&desktop.origin) else {
        return Vec::new();
    };
    let region = PixelRect::new(
        area.x - desktop.origin.x,
        area.y - desktop.origin.y,
        area.w,
        area.h,
    );
    let name = "region-overlay";
    tiles::upload(ctx, name, &desktop.image, &region, TextureOptions::NEAREST)
}

/// Shows the overlay windows for this frame and returns what the user decided.
pub fn show(
    ctx: &Context,
    selector: &mut RegionSelector,
    desktop: &Capture,
    state: &mut OverlayViewState,
    recording: bool,
) -> Vec<Action> {
    let mut actions = Vec::new();
    state.follow(desktop);
    let monitors = geometry::monitors_of(desktop);
    for monitor in &monitors {
        let session = Session {
            desktop,
            monitors: &monitors,
            bar: ActionBar { recording },
        };
        let id = ViewportId::from_hash_of(("region-overlay", monitor.id));
        let window_scale = state.window_scale(monitor);
        let raised =
            ctx.show_viewport_immediate(id, builder(monitor, window_scale), |ui, _class| {
                window(ui, monitor, &session, selector, state)
            });
        actions.extend(raised);
    }
    actions
}

fn builder(monitor: &Monitor, pixels_per_point: f32) -> ViewportBuilder {
    let (position, size) = geometry::window_for(monitor, pixels_per_point);
    ViewportBuilder::default()
        .with_title(t("app.name"))
        .with_decorations(false)
        .with_always_on_top()
        .with_resizable(false)
        .with_taskbar(false)
        .with_position(position)
        .with_inner_size(size)
}

/// What every overlay window of one selection shares.
struct Session<'a> {
    desktop: &'a Capture,
    monitors: &'a [Monitor],
    bar: ActionBar,
}

fn window(
    ui: &mut Ui,
    monitor: &Monitor,
    session: &Session<'_>,
    selector: &mut RegionSelector,
    state: &mut OverlayViewState,
) -> Option<Action> {
    let ctx = ui.ctx().clone();
    if let Some(native) = ctx.input(|i| i.viewport().native_pixels_per_point) {
        state.native_scales.insert(monitor.id, native);
    }
    if state.first_frame(monitor) {
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }
    if ctx.input(|i| i.viewport().close_requested()) {
        selector.cancel();
        return Some(Action::CancelRegion);
    }
    let bounds = ui.max_rect();
    ui.allocate_rect(bounds, Sense::click_and_drag());
    #[cfg(test)]
    state.bounds.insert(monitor.id, bounds);
    paint_snapshot(ui, monitor, session.desktop, state, bounds);
    let hint = chrome::hint_bar(&ctx, monitor, selector);
    let view = View {
        monitor,
        session,
        bounds,
        hint,
    };
    let (bar, choice) = view.actions(ui, selector);
    let controls: Vec<Rect> = [Some(hint), bar].into_iter().flatten().collect();
    let snapshot = Snapshot::read(&ctx, &monitor.rect, bounds.min, &controls);
    let outcome = match choice {
        Some(Choice::Cancel) => input::apply(selector, &escape()),
        Some(Choice::Confirm) => input::apply(selector, &enter()),
        None => input::apply(selector, &snapshot),
    };
    view.paint(ui, selector, &snapshot, &controls);
    let at = ctx.input(|i| i.pointer.interact_pos());
    let over_control = at.is_some_and(|p| controls.iter().any(|r| r.contains(p)));
    ctx.set_cursor_icon(if over_control {
        CursorIcon::Default
    } else {
        cursor(selector, snapshot.pointer)
    });
    action_for(outcome)
}

/// The buttons do what their keys do.
fn escape() -> Snapshot {
    Snapshot {
        escape: true,
        ..Snapshot::default()
    }
}

fn enter() -> Snapshot {
    Snapshot {
        confirm_key: true,
        ..Snapshot::default()
    }
}

/// One overlay window in one frame.
struct View<'a> {
    monitor: &'a Monitor,
    session: &'a Session<'a>,
    bounds: Rect,
    hint: Rect,
}

impl View<'_> {
    fn scene<'u>(&self, ui: &'u Ui) -> paint::Scene<'u> {
        let colors = theme::colors(ui.ctx());
        paint::Scene {
            painter: ui.painter(),
            bounds: self.bounds,
            monitor: self.monitor.rect,
            pixels_per_point: ui.ctx().pixels_per_point(),
            tone: if self.session.bar.recording {
                colors.error
            } else {
                colors.accent
            },
        }
    }

    /// The selection and its size badge, on the one window that shows most of it.
    fn badge(&self, ui: &Ui, selector: &RegionSelector) -> Option<(Rect, paint::Badge)> {
        let region = selector.rect().filter(|r| !r.is_empty())?;
        if host(self.session.monitors, &region) != Some(self.monitor.id) {
            return None;
        }
        let area = self.scene(ui).area(&region);
        let visible = area.intersect(self.bounds);
        let badge = paint::Badge::lay_out(ui.painter(), &region);
        Some((visible, badge.placed(visible, self.bounds, self.hint)))
    }

    /// The buttons stay away while the pointer is dragging.
    fn actions(&self, ui: &Ui, selector: &RegionSelector) -> (Option<Rect>, Option<Choice>) {
        let placed = self.badge(ui, selector).filter(|_| !selector.is_dragging());
        let Some((area, badge)) = placed else {
            return (None, None);
        };
        let size = self.session.bar.size(ui);
        let at = chrome::bar_origin(area, badge.rect, size, self.bounds, self.hint);
        let choice = self.session.bar.show(ui.ctx(), self.monitor, at);
        (Some(Rect::from_min_size(at, size)), choice)
    }

    fn paint(&self, ui: &Ui, selector: &RegionSelector, snapshot: &Snapshot, controls: &[Rect]) {
        let scene = self.scene(ui);
        scene.paint(selector.rect());
        let badge = self.badge(ui, selector).map(|(_, badge)| badge);
        let mut taken = controls.to_vec();
        taken.extend(badge.as_ref().map(|badge| badge.rect));
        if let Some(badge) = badge {
            badge.paint(ui.painter(), &theme::colors(ui.ctx()));
        }
        let at = ui.input(|i| i.pointer.interact_pos());
        let pointer = at.zip(snapshot.pointer);
        let Some((at, cursor)) =
            pointer.filter(|(at, _)| !controls.iter().any(|r| r.contains(*at)))
        else {
            return;
        };
        if selector.rect().is_none() {
            guides(ui, self.bounds, at, scene.tone);
        }
        let loupe = loupe::Loupe {
            capture: self.session.desktop,
            selector,
            bounds: self.bounds,
            tone: scene.tone,
            taken: &taken,
        };
        loupe.paint(ui.painter(), at, cursor);
    }
}

/// The monitor showing the largest part of `region`.
fn host(monitors: &[Monitor], region: &PixelRect) -> Option<u32> {
    let shown = |m: &Monitor| {
        let part = m.rect.intersect(region)?;
        Some((u64::from(part.w) * u64::from(part.h), m.id))
    };
    monitors.iter().filter_map(shown).max().map(|(_, id)| id)
}

/// Lines through the pointer that help to aim before anything is selected.
fn guides(ui: &Ui, bounds: Rect, at: Pos2, tone: egui::Color32) {
    let stroke = Stroke::new(1.0, tone);
    ui.painter().vline(at.x, bounds.y_range(), stroke);
    ui.painter().hline(bounds.x_range(), at.y, stroke);
}

fn action_for(outcome: Outcome) -> Option<Action> {
    match outcome {
        Outcome::Pending => None,
        Outcome::Confirmed(rect) => Some(Action::ConfirmRegion(rect)),
        Outcome::Cancelled => Some(Action::CancelRegion),
    }
}

fn paint_snapshot(
    ui: &Ui,
    monitor: &Monitor,
    desktop: &Capture,
    state: &mut OverlayViewState,
    bounds: Rect,
) {
    let ppp = ui.ctx().pixels_per_point();
    for tile in state.tiles(ui.ctx(), monitor, desktop) {
        let on_desktop = PixelRect::new(
            tile.area.x + desktop.origin.x,
            tile.area.y + desktop.origin.y,
            tile.area.w,
            tile.area.h,
        );
        let area = geometry::rect_to_window(&monitor.rect, &on_desktop, ppp)
            .translate(bounds.min.to_vec2());
        tile.paint(ui.painter(), area);
    }
}

fn cursor(selector: &RegionSelector, pointer: Option<Point>) -> CursorIcon {
    let Some(pos) = pointer else {
        return CursorIcon::Crosshair;
    };
    if let Some(handle) = selector.handle_at(pos) {
        return handle_cursor(handle);
    }
    match selector.rect() {
        Some(rect) if rect.contains(pos) => CursorIcon::Move,
        _ => CursorIcon::Crosshair,
    }
}

#[cfg(test)]
mod tests;
