//! A key combination shown as a chip.

use crate::theme::{self, SMALL_TEXT_SIZE};
use egui::{
    Align2, CornerRadius, FontId, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

pub fn kbd(ui: &mut Ui, keys: &str) -> Response {
    let colors = theme::colors(ui.ctx());
    let font = FontId::proportional(SMALL_TEXT_SIZE);
    let galley = ui
        .painter()
        .layout_no_wrap(keys.to_owned(), font.clone(), colors.dim);
    let (rect, response) =
        ui.allocate_exact_size(vec2(galley.size().x + 12.0, 20.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, keys));
    ui.painter().rect(
        rect,
        CornerRadius::same(4),
        colors.panel,
        Stroke::new(1.0, colors.border),
        StrokeKind::Inside,
    );
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, keys, font, colors.dim);
    response
}
