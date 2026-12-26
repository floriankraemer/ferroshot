//! A row that drops labels, least important first, until it fits instead of wrapping or clipping.

use crate::theme::CONTROL_HEIGHT;
use egui::{Align, Layout, Rect, Ui, UiBuilder, vec2};

/// Wider than any row, so that measuring never squeezes content.
const UNBOUNDED: f32 = 10_000.0;

/// The two groups of a row: the leading one on the left, the trailing one at the right edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Start,
    End,
}

/// `add` draws one side of the row at a drop level from 0 (everything) to `levels`: the label with
/// drop order `n` (1 goes first) is left out when `level >= n`. It also runs invisibly to measure.
pub fn fit_row(ui: &mut Ui, levels: usize, mut add: impl FnMut(&mut Ui, usize, Side)) {
    ui.push_id("fit-row", |ui| {
        let available = ui.available_width();
        let gap = ui.spacing().item_spacing.x;
        let mut fitting = None;
        // Every level is measured every time, which keeps the ids of the real widgets stable.
        for level in 0..=levels {
            let start = measure(ui, level, Side::Start, &mut add);
            let end = measure(ui, level, Side::End, &mut add);
            if fitting.is_none() && start + gap + end <= available {
                fitting = Some((level, end));
            }
        }
        let (level, end) =
            fitting.unwrap_or_else(|| (levels, measure(ui, levels + 1, Side::End, &mut add)));
        let layout = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(vec2(available, CONTROL_HEIGHT), layout, |ui| {
            add(ui, level, Side::Start);
            ui.add_space((ui.available_width() - end).max(0.0));
            add(ui, level, Side::End);
        });
    });
}

fn measure(
    ui: &mut Ui,
    level: usize,
    side: Side,
    add: &mut impl FnMut(&mut Ui, usize, Side),
) -> f32 {
    let area = Rect::from_min_size(ui.cursor().min, vec2(UNBOUNDED, CONTROL_HEIGHT));
    let builder = UiBuilder::new()
        .id_salt((level, side))
        .max_rect(area)
        .layout(Layout::left_to_right(Align::Center))
        .sizing_pass()
        .invisible();
    let mut probe = ui.new_child(builder);
    add(&mut probe, level, side);
    probe.min_rect().width()
}
