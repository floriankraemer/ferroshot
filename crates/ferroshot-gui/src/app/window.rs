// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Whether the main window is shown, as the user wants it and as the capture and recording allow it.

use egui::{Context, ViewportCommand};
use ferroshot_app::monitor::WindowArea;
use ferroshot_app::workflow::Progress;
use ferroshot_core::geometry::{Point, Rect};

pub struct Window {
    /// The user wants it on screen; a capture in progress hides it regardless.
    shown: bool,
    /// What the operating system was last told.
    applied: bool,
    /// Minimized to stay out of a recording.
    minimized: bool,
    /// The user asked for the window during a recording, so it stays.
    restored: bool,
    quitting: bool,
}

impl Window {
    pub fn new(shown: bool) -> Self {
        Self {
            shown,
            applied: shown,
            minimized: false,
            restored: false,
            quitting: false,
        }
    }

    pub fn show(&mut self) {
        self.shown = true;
        self.restored = self.minimized;
    }

    pub fn hide(&mut self) {
        self.shown = false;
    }

    pub fn toggle(&mut self) {
        if self.minimized || !self.shown {
            self.show();
        } else {
            self.hide();
        }
    }

    pub fn is_visible(&self) -> bool {
        self.applied && !self.minimized
    }

    /// Where the window is on the desktop; `None` while it is not on screen and on Wayland, which
    /// does not tell.
    pub fn area(&self, ctx: &Context) -> Option<WindowArea> {
        if !self.is_visible() {
            return None;
        }
        let (outer, scale) = ctx.input(|input| {
            let viewport = input.viewport();
            (viewport.outer_rect, viewport.native_pixels_per_point)
        });
        let pixels = outer? * ctx.pixels_per_point();
        let corner = |at: egui::Pos2| Point {
            x: at.x.round() as i32,
            y: at.y.round() as i32,
        };
        Some(WindowArea {
            rect: Rect::from_corners(corner(pixels.min), corner(pixels.max)),
            scale: scale.unwrap_or(1.0),
        })
    }

    pub fn wants_to_be_shown(&self) -> bool {
        self.shown
    }

    pub fn is_quitting(&self) -> bool {
        self.quitting
    }

    pub fn quit(&mut self, ctx: &Context) {
        self.quitting = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// Tells the operating system when the wanted visibility changed.
    pub fn sync(&mut self, ctx: &Context, progress: Progress, recording: bool) {
        self.sync_visible(ctx, progress);
        self.sync_minimized(ctx, recording);
    }

    fn sync_visible(&mut self, ctx: &Context, progress: Progress) {
        // A countdown stays on screen with its cancel button; the capture hides the window after it.
        let counting = matches!(progress, Progress::CountingDown { .. });
        let want = self.shown && (progress == Progress::Idle || counting);
        if want == self.applied {
            return;
        }
        self.applied = want;
        ctx.send_viewport_cmd(ViewportCommand::Visible(want));
        if want {
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
    }

    /// Minimizing keeps the window reachable through the task bar where there is no tray, and unlike
    /// hiding it also works on Wayland.
    fn sync_minimized(&mut self, ctx: &Context, recording: bool) {
        self.restored &= recording;
        let want = recording && self.applied && !self.restored;
        if want == self.minimized {
            return;
        }
        self.minimized = want;
        ctx.send_viewport_cmd(ViewportCommand::Minimized(want));
        if !want {
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
    }
}

/// The windows a capture in progress draws itself need egui to run although the main window is hidden.
pub fn needs_paint_while_hidden(progress: Progress) -> bool {
    matches!(progress, Progress::Selecting | Progress::WaitingForClick)
}
