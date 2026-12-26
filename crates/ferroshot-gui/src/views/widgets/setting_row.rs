//! One setting: its name and help on the left, its control on the right, stacked when narrow.

use egui::{Align, Label, Layout, RichText, Ui, vec2};

/// Below this width for name and help, the control moves under them.
const MIN_TEXT_WIDTH: f32 = 200.0;
const COLUMN_GAP: f32 = 16.0;

/// `control_width` is the column the control gets, e.g. 248 for a field and 36 for a switch.
pub fn setting_row(
    ui: &mut Ui,
    label: &str,
    help: Option<&str>,
    control_width: f32,
    control: impl FnOnce(&mut Ui),
) {
    let text_width = ui.available_width() - control_width - COLUMN_GAP;
    if text_width < MIN_TEXT_WIDTH {
        texts(ui, label, help);
        ui.horizontal(control);
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = COLUMN_GAP;
        ui.vertical(|ui| {
            ui.set_width(text_width);
            texts(ui, label, help);
        });
        let layout = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(vec2(control_width, 32.0), layout, |ui| {
            ui.set_width(control_width);
            ui.spacing_mut().item_spacing.x = crate::theme::GAP;
            control(ui);
        });
    });
}

fn texts(ui: &mut Ui, label: &str, help: Option<&str>) {
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.add(Label::new(label).wrap());
    if let Some(help) = help {
        ui.add(Label::new(RichText::new(help).small().weak()).wrap());
    }
}
