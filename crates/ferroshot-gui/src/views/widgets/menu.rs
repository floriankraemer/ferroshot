//! Popups opened by a button: a menu of actions and a panel of options. Esc closes both.

use super::focus_ring;
use crate::icons::{self, Icon};
use crate::theme::{self, CONTROL_HEIGHT, GAP};
use egui::{
    CornerRadius, FontSelection, Frame, Margin, Popup, PopupCloseBehavior, Rect, Response, Role,
    Sense, TextStyle, TextWrapMode, Ui, Vec2, Widget, WidgetInfo, WidgetText, pos2, vec2,
};

const MENU_WIDTH: f32 = 220.0;
const POPOVER_WIDTH: f32 = 320.0;
const ICON_PT: f32 = 16.0;
const PADDING: f32 = 8.0;

/// Clicking `trigger` opens the menu; choosing an item closes it.
pub fn menu(trigger: &Response, add: impl FnOnce(&mut Ui)) {
    Popup::menu(trigger).width(MENU_WIDTH).show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        add(ui);
    });
}

/// Like [`menu`] for options: it stays open until a click outside.
pub fn popover(trigger: &Response, add: impl FnOnce(&mut Ui)) {
    let frame = Frame::popup(&trigger.ctx.global_style())
        .inner_margin(Margin::same(super::CONTENT_PADDING));
    Popup::from_toggle_button_response(trigger)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .width(POPOVER_WIDTH - 2.0 * f32::from(super::CONTENT_PADDING))
        .frame(frame)
        .show(add);
}

/// One action of a menu. Disable it with `ui.add_enabled`.
#[must_use = "add it to a menu"]
pub struct MenuItem<'a> {
    icon: Icon,
    label: &'a str,
    shortcut: Option<&'a str>,
}

impl<'a> MenuItem<'a> {
    pub fn new(icon: Icon, label: &'a str) -> Self {
        Self {
            icon,
            label,
            shortcut: None,
        }
    }

    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }
}

impl Widget for MenuItem<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let galley = |text: WidgetText, style| {
            text.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                FontSelection::Style(style),
            )
        };
        let label = galley(self.label.into(), TextStyle::Button);
        let shortcut = self.shortcut.map(|s| galley(s.into(), TextStyle::Small));
        let shortcut_width = shortcut.as_ref().map_or(0.0, |g| g.size().x + 2.0 * GAP);
        let natural = 2.0 * PADDING + ICON_PT + GAP + label.size().x + shortcut_width;
        let size = vec2(natural.max(ui.available_width()), CONTROL_HEIGHT);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, self.label));
        let colors = theme::colors(ui.ctx());
        if enabled && (response.hovered() || response.has_focus()) {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(4), colors.hi);
        }
        let middle = |height: f32| rect.center().y - height / 2.0;
        let mut x = rect.left() + PADDING;
        let area = Rect::from_min_size(pos2(x, middle(ICON_PT)), Vec2::splat(ICON_PT));
        icons::image(ui.ctx(), self.icon, ICON_PT)
            .tint(colors.text)
            .paint_at(ui, area);
        x += ICON_PT + GAP;
        let at = pos2(x, middle(label.size().y));
        ui.painter()
            .galley_with_override_text_color(at, label, colors.text);
        if let Some(shortcut) = shortcut {
            let at = pos2(
                rect.right() - PADDING - shortcut.size().x,
                middle(shortcut.size().y),
            );
            ui.painter()
                .galley_with_override_text_color(at, shortcut, colors.dim);
        }
        focus_ring(ui, &response, 4);
        response
    }
}
