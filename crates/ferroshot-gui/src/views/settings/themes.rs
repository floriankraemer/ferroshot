//! The themes to pick from, each shown in its own colours.

use crate::icons::{self, Icon};
use crate::theme::{self, BOX_RADIUS, Colors, DEFAULT_THEME, GAP, Palette, SYSTEM};
use egui::{
    Align2, CornerRadius, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, Ui,
    WidgetInfo, pos2, vec2,
};

const MIN_WIDTH: f32 = 132.0;
const HEIGHT: f32 = 76.0;
const INSET: f32 = 4.0;
const PREVIEW_HEIGHT: f32 = 44.0;
const CHECK_PT: f32 = 16.0;

/// Stores the id of the picked theme. A stored id that no theme has shows as the default.
pub fn theme_tiles(ui: &mut Ui, stored: &mut String) {
    let themes = theme::choices();
    let selected = themes
        .iter()
        .map(|(id, _)| *id)
        .find(|id| *id == stored.as_str())
        .unwrap_or(DEFAULT_THEME);
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    let columns = ((ui.available_width() + GAP) / (MIN_WIDTH + GAP)).max(1.0) as usize;
    let width = (ui.available_width() - GAP * (columns - 1) as f32) / columns as f32;
    for chunk in themes.chunks(columns) {
        ui.horizontal(|ui| tile_row(ui, chunk, width, selected, stored));
    }
}

fn tile_row(
    ui: &mut Ui,
    themes: &[(&str, String)],
    width: f32,
    selected: &str,
    stored: &mut String,
) {
    for (id, name) in themes {
        if tile(ui, id, name, width, *id == selected).clicked() {
            *stored = (*id).to_owned();
        }
    }
}

fn tile(ui: &mut Ui, id: &str, name: &str, width: f32, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, name));
    if ui.is_rect_visible(rect) {
        let colors = theme::colors(ui.ctx());
        outline(ui, &colors, &response, selected);
        let preview = Rect::from_min_size(
            rect.min + vec2(INSET, INSET),
            vec2(width - 2.0 * INSET, PREVIEW_HEIGHT),
        );
        sample(ui, id, preview);
        caption(ui, name, preview, selected);
    }
    response.on_hover_text(name)
}

fn outline(ui: &Ui, colors: &Colors, response: &Response, selected: bool) {
    let (width, tone) = match (selected, response.hovered() || response.has_focus()) {
        (true, _) => (2.0, colors.accent),
        (false, true) => (1.0, colors.control),
        (false, false) => (1.0, colors.border),
    };
    let radius = CornerRadius::same(BOX_RADIUS);
    let stroke = Stroke::new(width, tone);
    ui.painter()
        .rect_stroke(response.rect, radius, stroke, StrokeKind::Inside);
}

/// Following the system shows both of its themes side by side.
fn sample(ui: &Ui, id: &str, area: Rect) {
    if id != SYSTEM {
        swatch(ui, &theme::find(id).palette, area);
        return;
    }
    let (left, right) = area.split_left_right_at_fraction(0.5);
    swatch(ui, &theme::find(DEFAULT_THEME).palette, left);
    swatch(ui, &theme::find("light").palette, right);
}

/// Two lines of text and an accent button, as a miniature of a panel.
fn swatch(ui: &Ui, palette: &Palette, area: Rect) {
    let painter = ui.painter();
    painter.rect_filled(area, CornerRadius::same(5), palette.panel);
    let room = area.shrink(8.0);
    let bars = [
        (0.0, room.width() * 0.8, 4.0, palette.text),
        (8.0, room.width() * 0.55, 4.0, palette.dim),
        (16.0, room.width().min(24.0), 8.0, palette.accent),
    ];
    for (top, width, height, color) in bars {
        let at = pos2(room.left(), room.top() + top + 2.0);
        let bar = Rect::from_min_size(at, vec2(width, height));
        painter.rect_filled(bar, CornerRadius::same(2), color);
    }
}

/// The name below the preview, with a check mark in front when picked.
fn caption(ui: &Ui, name: &str, preview: Rect, selected: bool) {
    let colors = theme::colors(ui.ctx());
    let line = Rect::from_min_size(
        pos2(preview.left() + INSET, preview.bottom() + INSET),
        vec2(preview.width() - INSET, 20.0),
    );
    let mut left = line.left();
    if selected {
        let at = pos2(left, line.center().y - CHECK_PT / 2.0);
        icons::image(ui.ctx(), Icon::Apply, CHECK_PT)
            .tint(colors.text)
            .paint_at(ui, Rect::from_min_size(at, vec2(CHECK_PT, CHECK_PT)));
        left += CHECK_PT + INSET;
    }
    let font = TextStyle::Small.resolve(ui.style());
    ui.painter().with_clip_rect(line).text(
        pos2(left, line.center().y),
        Align2::LEFT_CENTER,
        name,
        font,
        colors.text,
    );
}
