//! The search field and the list of pages, with the note that changes apply at once.

use super::SettingsView;
use super::registry::GROUPS;
use super::tab::Tab;
use crate::icons::{self, Icon};
use crate::theme::{self, CONTROL_HEIGHT, CONTROL_RADIUS, Colors};
use crate::views::widgets::{Button, Kind};
use egui::{
    Align2, CornerRadius, Label, Layout, Margin, Rect, Response, RichText, Role, ScrollArea, Sense,
    Stroke, StrokeKind, TextEdit, TextStyle, TextWrapMode, Ui, WidgetInfo, pos2, vec2,
};
use ferroshot_app::i18n::t;

const ICON_PT: f32 = 16.0;
const ITEM_PADDING: f32 = 10.0;
const SEARCH_GAP: f32 = 8.0;
const FIELD_INSET: i8 = 32;

impl SettingsView {
    pub(super) fn sidebar(&mut self, ui: &mut Ui) {
        let up = Layout::bottom_up(egui::Align::Min);
        ui.with_layout(up, |ui| {
            let note = RichText::new(t("settings.autosave")).small().weak();
            ui.add(Label::new(note).wrap());
            ui.with_layout(Layout::top_down(egui::Align::Min), |ui| {
                self.search(ui);
                ui.add_space(SEARCH_GAP);
                ScrollArea::vertical().show(ui, |ui| self.pages(ui));
            });
        });
    }

    fn search(&mut self, ui: &mut Ui) {
        let right = if self.searching() { FIELD_INSET } else { 8 };
        let field = TextEdit::singleline(&mut self.query)
            .hint_text(t("settings.search"))
            .desired_width(f32::INFINITY)
            .min_size(vec2(0.0, CONTROL_HEIGHT))
            .margin(Margin {
                left: FIELD_INSET,
                right,
                top: 4,
                bottom: 4,
            })
            .align(Align2::LEFT_CENTER);
        let rect = ui.add(field).rect;
        let dim = theme::colors(ui.ctx()).dim;
        let size = vec2(ICON_PT, ICON_PT);
        let at = pos2(rect.left() + 9.0, rect.center().y - ICON_PT / 2.0);
        icons::image(ui.ctx(), Icon::Search, ICON_PT)
            .tint(dim)
            .paint_at(ui, Rect::from_min_size(at, size));
        if self.searching() {
            self.clear_button(ui, rect);
        }
    }

    fn clear_button(&mut self, ui: &mut Ui, field: Rect) {
        let side = vec2(CONTROL_HEIGHT - 4.0, CONTROL_HEIGHT - 4.0);
        let corner = pos2(
            field.right() - side.x - 2.0,
            field.center().y - side.y / 2.0,
        );
        let clear = Button::icon_only(Icon::Cancel, t("ui.clear_search")).kind(Kind::Ghost);
        if ui.put(Rect::from_min_size(corner, side), clear).clicked() {
            self.query.clear();
        }
    }

    fn pages(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 2.0;
        let query = self.query.trim().to_lowercase();
        for tab in Tab::ALL {
            let selected = self.tab == tab && !self.searching();
            let dimmed =
                self.searching() && !GROUPS.iter().any(|g| g.tab == tab && g.matches(&query));
            if page_button(ui, tab, selected, dimmed).clicked() {
                self.tab = tab;
                self.query.clear();
            }
        }
    }
}

/// A full-width entry with icon and name; a long name takes a second line.
fn page_button(ui: &mut Ui, tab: Tab, selected: bool, dimmed: bool) -> Response {
    let colors = theme::colors(ui.ctx());
    let width = ui.available_width();
    let text_left = ITEM_PADDING * 2.0 + ICON_PT;
    let font = TextStyle::Body.resolve(ui.style());
    let tone = tone(&colors, selected, dimmed);
    let galley = egui::WidgetText::from(RichText::new(tab.label()).font(font).color(tone))
        .into_galley(
            ui,
            Some(TextWrapMode::Wrap),
            width - text_left - ITEM_PADDING,
            TextStyle::Body,
        );
    let height = (galley.size().y + 8.0).max(CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, tab.label()));
    paint_item(ui, rect, &response, selected);
    let size = vec2(ICON_PT, ICON_PT);
    let at =
        Align2::LEFT_CENTER.align_size_within_rect(size, rect.shrink2(vec2(ITEM_PADDING, 0.0)));
    icons::image(ui.ctx(), tab.icon(), ICON_PT)
        .tint(tone)
        .paint_at(ui, at);
    let at = pos2(
        rect.left() + text_left,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(at, galley, tone);
    response
}

fn tone(colors: &Colors, selected: bool, dimmed: bool) -> egui::Color32 {
    match (selected, dimmed) {
        (true, _) => colors.selected_text,
        (false, true) => colors.dim,
        (false, false) => colors.text,
    }
}

fn paint_item(ui: &Ui, rect: Rect, response: &Response, selected: bool) {
    let colors = theme::colors(ui.ctx());
    let radius = CornerRadius::same(CONTROL_RADIUS);
    if selected {
        let edge = Stroke::new(1.0, colors.accent);
        ui.painter()
            .rect(rect, radius, colors.selected_bg, edge, StrokeKind::Inside);
    } else if response.hovered() {
        ui.painter().rect_filled(rect, radius, colors.hi);
    }
    if response.has_focus() {
        let ring = Stroke::new(2.0, colors.accent);
        ui.painter()
            .rect_stroke(rect, radius, ring, StrokeKind::Inside);
    }
}
