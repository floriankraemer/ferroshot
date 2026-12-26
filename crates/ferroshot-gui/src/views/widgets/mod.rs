//! The widgets every view is built from. Views compose these and do not restyle them.

mod brackets;
mod button;
mod diagram;
mod fit;
mod kbd;
mod menu;
mod segmented;
mod setting_row;
mod slider;
mod swatch;
mod toggle;

pub use brackets::corner_brackets;
pub use button::{Button, Kind, split_button};
pub use diagram::mode_diagram;
pub use fit::{Side, fit_row};
pub use kbd::kbd;
pub use menu::{MenuItem, menu, popover};
pub use segmented::{Segment, segmented};
pub use setting_row::setting_row;
pub use slider::ValueSlider;
pub use swatch::swatch;
pub use toggle::toggle;

use crate::theme;
use egui::{CornerRadius, Response, Stroke, StrokeKind, Ui};

/// Space around the content of every window and dialog.
pub const CONTENT_PADDING: i8 = 12;

/// The 2 px accent outline, 2 px outside the widget, of whatever has the keyboard focus.
fn focus_ring(ui: &Ui, response: &Response, radius: u8) {
    if !response.has_focus() {
        return;
    }
    ui.painter().rect_stroke(
        response.rect.expand(2.0),
        CornerRadius::same(radius + 2),
        Stroke::new(2.0, theme::colors(ui.ctx()).accent),
        StrokeKind::Outside,
    );
}

/// The name of a control, with its shortcut in bold, shown on hover, also while disabled.
fn tooltip(response: Response, text: &str, shortcut: Option<&str>) -> Response {
    let show = |ui: &mut Ui| {
        ui.horizontal(|ui| {
            ui.label(text);
            if let Some(shortcut) = shortcut {
                ui.strong(shortcut);
            }
        });
    };
    response.on_hover_ui(show).on_disabled_hover_ui(show)
}

#[cfg(test)]
mod tests;
