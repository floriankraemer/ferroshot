//! One setting: its name and help on the left, its control on the right, stacked when narrow.

use egui::{Align, Id, Label, Layout, RichText, TextStyle, Ui, vec2};

/// Below this width for name and help, the control moves under them.
const MIN_TEXT_WIDTH: f32 = 112.0;
const COLUMN_GAP: f32 = 16.0;
const CONTROL_HEIGHT: f32 = 32.0;

/// `control_width` is the column the control gets, e.g. 248 for a field and 36 for a switch. A
/// control narrower than its column sits at the right. A control made of several widgets allocates
/// its own left-to-right row. `control` gets the id of the name, to be `labelled_by` it.
pub fn setting_row(
    ui: &mut Ui,
    label: &str,
    help: Option<&str>,
    control_width: f32,
    control: impl FnOnce(&mut Ui, Id),
) {
    let text_width = ui.available_width() - control_width - COLUMN_GAP;
    if text_width < MIN_TEXT_WIDTH {
        let name = texts(ui, label, help);
        ui.horizontal(|ui| control(ui, name));
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = COLUMN_GAP;
        let name = ui
            .vertical(|ui| {
                ui.set_width(text_width);
                if help.is_none() {
                    // A single line of text sits in the middle of the control's height.
                    ui.add_space((CONTROL_HEIGHT - ui.text_style_height(&TextStyle::Body)) / 2.0);
                }
                texts(ui, label, help)
            })
            .inner;
        let layout = Layout::right_to_left(Align::Center);
        ui.allocate_ui_with_layout(vec2(control_width, CONTROL_HEIGHT), layout, |ui| {
            ui.set_width(control_width);
            ui.spacing_mut().item_spacing.x = crate::theme::GAP;
            control(ui, name);
        });
    });
}

fn texts(ui: &mut Ui, label: &str, help: Option<&str>) -> Id {
    ui.spacing_mut().item_spacing.y = 2.0;
    let name = ui.add(Label::new(label).wrap()).id;
    if let Some(help) = help {
        ui.add(Label::new(RichText::new(help).small().weak()).wrap());
    }
    name
}
