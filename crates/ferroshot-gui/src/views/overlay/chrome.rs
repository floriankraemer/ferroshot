// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The controls floating over the snapshot: the hint bar at the top and, next to a selection,
//! the buttons to confirm or cancel it.

use super::place::{first_free, keep};
use crate::icons::Icon;
use crate::theme::{self, CONTROL_HEIGHT, GAP};
use crate::views::CONTENT_PADDING;
use crate::views::widgets::{Button, Kind};
use egui::{
    Align2, Area, Context, CornerRadius, Frame, Id, Key, Margin, Order, Pos2, Rect, Stroke, Ui,
    Vec2, pos2, vec2,
};
use ferroshot_app::i18n::t;
use ferroshot_app::region::RegionSelector;
use ferroshot_core::geometry::Monitor;

const BAR_GAP: f32 = 10.0;

/// The instructions at the top of the window; returns the area they cover.
pub fn hint_bar(ctx: &Context, monitor: &Monitor, selector: &mut RegionSelector) -> Rect {
    let offer_last = selector.rect().is_none() && selector.last().is_some();
    let colors = theme::colors(ctx);
    let area = Area::new(Id::unique(("region-hint", monitor.id)))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_TOP, vec2(0.0, f32::from(CONTENT_PADDING)));
    let shown = area.show(ctx, |ui| {
        let frame = Frame::popup(ui.style())
            .fill(colors.panel)
            .stroke(Stroke::new(1.0, colors.control))
            .corner_radius(CornerRadius::same(theme::BOX_RADIUS))
            .inner_margin(Margin::same(CONTENT_PADDING));
        frame.show(ui, |ui| {
            ui.horizontal(|ui| instructions(ui, selector, offer_last));
        });
    });
    shown.response.rect
}

fn instructions(ui: &mut Ui, selector: &mut RegionSelector, offer_last: bool) {
    ui.label(t("region.hint"));
    if !offer_last {
        return;
    }
    let button = Button::new(t("region.use_last")).icon(Icon::HISTORY);
    if ui.add(button).clicked() {
        selector.restore_last();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Confirm,
    Cancel,
}

/// The Cancel and Confirm buttons; while recording, confirming is what starts the video.
#[derive(Clone, Copy)]
pub struct ActionBar {
    pub recording: bool,
}

impl ActionBar {
    fn cancel(self) -> Button<'static> {
        Button::new(t("cmd.cancel"))
            .icon(Icon::CANCEL)
            .shortcut(Key::Escape.name())
    }

    fn confirm(self) -> Button<'static> {
        let (label, icon, kind) = if self.recording {
            (t("record.record"), Icon::RECORD_DOT, Kind::Danger)
        } else {
            (t("cmd.confirm"), Icon::APPLY, Kind::Primary)
        };
        Button::new(label)
            .icon(icon)
            .kind(kind)
            .shortcut(Key::Enter.name())
    }

    pub fn size(self, ui: &Ui) -> Vec2 {
        let width = self.cancel().width(ui) + GAP + self.confirm().width(ui);
        vec2(width, CONTROL_HEIGHT)
    }

    pub fn show(self, ctx: &Context, monitor: &Monitor, at: Pos2) -> Option<Choice> {
        let area = Area::new(Id::unique(("region-actions", monitor.id)))
            .order(Order::Foreground)
            .fixed_pos(at);
        let shown = area.show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                let cancel = ui.add(self.cancel()).clicked();
                let confirm = ui.add(self.confirm()).clicked();
                let chosen = confirm.then_some(Choice::Confirm);
                chosen.or(cancel.then_some(Choice::Cancel))
            })
            .inner
        });
        shown.inner
    }
}

/// Below the selection; else above it and its size badge; else inside it.
pub fn bar_origin(selection: Rect, badge: Rect, size: Vec2, bounds: Rect, hint: Rect) -> Pos2 {
    let x = keep(selection.min.x, size.x, bounds.min.x, bounds.max.x);
    let spots = [
        selection.max.y + BAR_GAP,
        selection.min.y.min(badge.min.y) - BAR_GAP - size.y,
        selection.max.y - BAR_GAP - size.y,
        badge.max.y + BAR_GAP,
    ]
    .map(|y| pos2(x, y));
    first_free(&spots, size, bounds, &[badge, hint])
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
    const SIZE: Vec2 = vec2(200.0, 32.0);
    const HINT: Rect = Rect::from_min_max(pos2(200.0, 12.0), pos2(600.0, 70.0));

    fn placed(top: f32, bottom: f32) -> (Rect, Rect) {
        let selection = Rect::from_min_max(pos2(100.0, top), pos2(400.0, bottom));
        let badge = Rect::from_min_size(pos2(100.0, (top - 26.0).max(0.0)), vec2(80.0, 20.0));
        let at = bar_origin(selection, badge, SIZE, BOUNDS, HINT);
        let bar = Rect::from_min_size(at, SIZE);
        assert!(BOUNDS.contains_rect(bar), "{bar:?}");
        assert!(!bar.intersects(badge) && !bar.intersects(HINT), "{bar:?}");
        (selection, bar)
    }

    #[test]
    fn the_buttons_go_below_the_selection() {
        let (selection, bar) = placed(100.0, 300.0);
        assert_eq!(bar.min, pos2(100.0, selection.max.y + 10.0));
    }

    #[test]
    fn at_the_bottom_edge_the_buttons_flip_above_the_badge() {
        let (selection, bar) = placed(300.0, 595.0);
        assert!(bar.max.y < selection.min.y);
    }

    #[test]
    fn a_full_height_selection_keeps_the_buttons_inside() {
        let (selection, bar) = placed(0.0, 600.0);
        assert!(selection.contains_rect(bar));
    }
}
