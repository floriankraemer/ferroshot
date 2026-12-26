//! The push button in its four kinds, with a label, an icon or both.

use super::{focus_ring, tooltip};
use crate::icons::{self, Icon};
use crate::theme::{self, CONTROL_HEIGHT, CONTROL_RADIUS, Colors, GAP, mix};
use egui::{
    Color32, CornerRadius, FontSelection, Galley, Rect, Response, Role, Sense, Stroke, StrokeKind,
    TextStyle, TextWrapMode, Ui, Vec2, Widget, WidgetInfo, WidgetText, pos2, vec2,
};
use std::sync::Arc;

const PADDING: f32 = 12.0;
const ICON_PT: f32 = 16.0;
const LARGE_ICON_PT: f32 = 20.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Normal,
    /// The main action: accent fill.
    Primary,
    /// Record and stop: error fill.
    Danger,
    /// No frame until hovered.
    Ghost,
}

/// Disable it with `ui.add_enabled`.
#[must_use = "add it to a ui"]
pub struct Button<'a> {
    name: &'a str,
    text: Option<&'a str>,
    icon: Option<Icon>,
    icon_pt: f32,
    trailing: Option<Icon>,
    kind: Kind,
    shortcut: Option<&'a str>,
    hint: Option<&'a str>,
    selected: Option<bool>,
    pub(super) corners: CornerRadius,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            name: label,
            text: Some(label),
            icon: None,
            icon_pt: ICON_PT,
            trailing: None,
            kind: Kind::Normal,
            shortcut: None,
            hint: None,
            selected: None,
            corners: CornerRadius::same(CONTROL_RADIUS),
        }
    }

    /// A square button showing only the icon; `name` is its tooltip and accessible name.
    pub fn icon_only(icon: Icon, name: &'a str) -> Self {
        Self {
            text: None,
            hint: Some(name),
            kind: Kind::Ghost,
            ..Self::new(name).icon(icon)
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// An icon after the label, such as the chevron of a button that opens something.
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }

    /// What is written on the button, when that is not its name; `None` leaves only the icon.
    pub fn text(mut self, text: Option<&'a str>) -> Self {
        self.text = text;
        self
    }

    /// The width it will take, for centring a row.
    pub fn width(&self, ui: &Ui) -> f32 {
        self.size(self.galley(ui).as_deref()).x
    }

    /// The 20 px icon of the tool rail.
    pub fn large_icon(mut self) -> Self {
        self.icon_pt = LARGE_ICON_PT;
        self
    }

    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    /// Shown in the tooltip after the name.
    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// A tooltip saying more than the visible label.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Makes it a toggle button showing whether it is on.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    fn galley(&self, ui: &Ui) -> Option<Arc<Galley>> {
        let text = self.text?;
        let mut rich = egui::RichText::new(text);
        if matches!(self.kind, Kind::Primary | Kind::Danger) {
            rich = rich.strong();
        }
        Some(WidgetText::from(rich).into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            FontSelection::Style(TextStyle::Button),
        ))
    }

    fn size(&self, galley: Option<&Galley>) -> Vec2 {
        let icon = self.icon.map_or(0.0, |_| self.icon_pt);
        if galley.is_none() && self.trailing.is_none() {
            return vec2(CONTROL_HEIGHT, CONTROL_HEIGHT);
        }
        let content = self.content_width(icon, galley);
        vec2(2.0 * PADDING + content, CONTROL_HEIGHT)
    }

    fn content_width(&self, icon: f32, galley: Option<&Galley>) -> f32 {
        let text = galley.map(|g| g.size().x);
        let trailing = self.trailing.map(|_| self.icon_pt);
        let parts = [Some(icon).filter(|w| *w > 0.0), text, trailing];
        let parts = parts.into_iter().flatten();
        let gaps = GAP * parts.clone().count().saturating_sub(1) as f32;
        parts.sum::<f32>() + gaps
    }

    fn paint(&self, ui: &Ui, response: &Response, galley: Option<Arc<Galley>>) {
        let look = Look::of(self, &theme::colors(ui.ctx()), response);
        let rect = response.rect;
        ui.painter().rect(
            rect,
            self.corners,
            look.fill,
            look.stroke,
            StrokeKind::Inside,
        );
        let icon_width = self.icon.map_or(0.0, |_| self.icon_pt);
        let mut x = rect.center().x - self.content_width(icon_width, galley.as_deref()) / 2.0;
        let paint_icon = |icon: Icon, x: f32| {
            let area = Rect::from_min_size(
                pos2(x, rect.center().y - self.icon_pt / 2.0),
                Vec2::splat(self.icon_pt),
            );
            icons::image(ui.ctx(), icon, self.icon_pt)
                .tint(look.text)
                .paint_at(ui, area);
        };
        if let Some(icon) = self.icon {
            paint_icon(icon, x);
            x += self.icon_pt + GAP;
        }
        if let Some(galley) = galley {
            let y = rect.center().y - galley.size().y / 2.0;
            let width = galley.size().x;
            ui.painter()
                .galley_with_override_text_color(pos2(x, y), galley, look.text);
            x += width + GAP;
        }
        if let Some(icon) = self.trailing {
            paint_icon(icon, x);
        }
    }
}

struct Look {
    fill: Color32,
    stroke: Stroke,
    text: Color32,
}

impl Look {
    fn of(button: &Button<'_>, c: &Colors, response: &Response) -> Self {
        let hovered = response.enabled() && response.hovered();
        let pressed = response.is_pointer_button_down_on();
        if button.selected == Some(true) {
            return Self::filled(c.selected_bg, c.accent, c.selected_text);
        }
        let hi = if pressed { c.border } else { c.hi };
        let edge = if hovered { c.control } else { c.border };
        match button.kind {
            Kind::Normal => Self::filled(hi, edge, c.text),
            Kind::Primary => {
                let fill = if hovered { c.accent_hover } else { c.accent };
                Self::filled(fill, fill, c.on_accent)
            }
            Kind::Danger => {
                let fill = if hovered {
                    mix(c.error, c.text, 0.18)
                } else {
                    c.error
                };
                Self::filled(fill, fill, c.on_error)
            }
            Kind::Ghost if hovered => Self::filled(hi, c.border, c.text),
            Kind::Ghost => Self::filled(Color32::TRANSPARENT, Color32::TRANSPARENT, c.text),
        }
    }

    fn filled(fill: Color32, edge: Color32, text: Color32) -> Self {
        Self {
            fill,
            stroke: Stroke::new(1.0, edge),
            text,
        }
    }
}

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let galley = self.galley(ui);
        let size = self.size(galley.as_deref());
        let (_, response) = ui.allocate_exact_size(size, Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| match self.selected {
            Some(on) => WidgetInfo::selected(Role::Button, enabled, on, self.name),
            None => WidgetInfo::labeled(Role::Button, enabled, self.name),
        });
        if ui.is_rect_visible(response.rect) {
            self.paint(ui, &response, galley);
            focus_ring(ui, &response, CONTROL_RADIUS);
        }
        if self.hint.is_none() && self.shortcut.is_none() {
            return response;
        }
        tooltip(response, self.hint.unwrap_or(self.name), self.shortcut)
    }
}

/// Two joined buttons: the action and, narrow beside it, the trigger of its alternatives.
/// Returns both responses; attach a [`super::menu`] to the second.
pub fn split_button(
    ui: &mut Ui,
    mut main: Button<'_>,
    mut more: Button<'_>,
) -> (Response, Response) {
    main.corners = CornerRadius {
        ne: 0,
        se: 0,
        ..main.corners
    };
    more.corners = CornerRadius {
        nw: 0,
        sw: 0,
        ..more.corners
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        (ui.add(main), ui.add(more))
    })
    .inner
}
