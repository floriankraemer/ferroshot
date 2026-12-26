//! A row of mutually exclusive choices; the arrow keys move inside it.

use super::{focus_ring, tooltip};
use crate::icons::{self, Icon};
use crate::theme::{self, BOX_RADIUS, CONTROL_RADIUS, Colors, GAP};
use egui::{
    Color32, CornerRadius, EventFilter, FontSelection, Galley, Key, Modifiers, Rect, Response,
    Role, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, Vec2, WidgetInfo, WidgetText,
    pos2, vec2,
};
use std::sync::Arc;

const HEIGHT: f32 = 28.0;
const MIN_WIDTH: f32 = 32.0;
const PADDING: f32 = 8.0;
const ICON_PT: f32 = 16.0;
/// Space between the track and the segments, and between segments.
const INSET: f32 = 3.0;
const SPACING: f32 = 2.0;

pub struct Segment<'a, T> {
    value: T,
    name: &'a str,
    icon: Option<Icon>,
    show_name: bool,
    min_width: f32,
    help: Option<&'a str>,
    shortcut: Option<&'a str>,
}

impl<'a, T> Segment<'a, T> {
    /// A segment showing `name` as text.
    pub fn new(value: T, name: &'a str) -> Self {
        Self {
            value,
            name,
            icon: None,
            show_name: true,
            min_width: MIN_WIDTH,
            help: None,
            shortcut: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether the name is visible; when not, it is still the accessible name and the tooltip.
    pub fn show_name(mut self, show: bool) -> Self {
        self.show_name = show;
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// A second line for the tooltip.
    pub fn help(mut self, help: &'a str) -> Self {
        self.help = Some(help);
        self
    }

    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    fn layout(&self, ui: &Ui) -> Laid {
        let galley = self.show_name.then(|| {
            WidgetText::from(self.name).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                FontSelection::Style(TextStyle::Button),
            )
        });
        let icon = self.icon.map_or(0.0, |_| ICON_PT);
        let text = galley.as_ref().map_or(0.0, |g| g.size().x);
        let gap = if icon > 0.0 && text > 0.0 { GAP } else { 0.0 };
        Laid {
            content: icon + gap + text,
            width: (2.0 * PADDING + icon + gap + text).max(self.min_width),
            galley,
        }
    }

    fn tooltip(&self, response: Response) -> Response {
        if self.show_name && self.help.is_none() && self.shortcut.is_none() {
            return response;
        }
        let text = match self.help {
            Some(help) => format!("{}\n{help}", self.name),
            None => self.name.to_owned(),
        };
        tooltip(response, &text, self.shortcut)
    }
}

struct Laid {
    content: f32,
    width: f32,
    galley: Option<Arc<Galley>>,
}

/// Returns the value the user picked, if it differs from `current`.
pub fn segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    current: T,
    segments: &[Segment<'_, T>],
) -> Option<T> {
    let laid: Vec<Laid> = segments.iter().map(|segment| segment.layout(ui)).collect();
    let widths: f32 = laid.iter().map(|l| l.width).sum();
    let gaps = SPACING * segments.len().saturating_sub(1) as f32;
    let size = vec2(widths + gaps + 2.0 * INSET, HEIGHT + 2.0 * INSET);
    let (track, group) = ui.allocate_exact_size(size, Sense::hover());
    let colors = theme::colors(ui.ctx());
    ui.painter().rect(
        track,
        CornerRadius::same(BOX_RADIUS),
        colors.bg,
        Stroke::new(1.0, colors.border),
        StrokeKind::Inside,
    );
    let mut x = track.left() + INSET;
    let mut responses = Vec::with_capacity(segments.len());
    for (index, (segment, laid)) in segments.iter().zip(laid).enumerate() {
        let rect = Rect::from_min_size(pos2(x, track.top() + INSET), vec2(laid.width, HEIGHT));
        x = rect.right() + SPACING;
        let response = ui.interact(rect, group.id.with(index), Sense::click());
        paint(
            ui,
            &response,
            segment,
            laid,
            segment.value == current,
            &colors,
        );
        responses.push(response);
    }
    move_focus(ui, &responses);
    let mut picked = None;
    for (segment, response) in segments.iter().zip(responses) {
        let response = segment.tooltip(response);
        if response.clicked() && segment.value != current {
            picked = Some(segment.value);
        }
    }
    picked
}

fn paint<T>(
    ui: &Ui,
    response: &Response,
    segment: &Segment<'_, T>,
    laid: Laid,
    checked: bool,
    colors: &Colors,
) {
    let enabled = ui.is_enabled();
    response
        .widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, checked, segment.name));
    let (fill, edge, ink) = if checked {
        (colors.selected_bg, colors.accent, colors.selected_text)
    } else if enabled && response.hovered() {
        (colors.hi, Color32::TRANSPARENT, colors.text)
    } else {
        (Color32::TRANSPARENT, Color32::TRANSPARENT, colors.text)
    };
    let rect = response.rect;
    ui.painter().rect(
        rect,
        CornerRadius::same(CONTROL_RADIUS),
        fill,
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );
    let mut x = rect.center().x - laid.content / 2.0;
    if let Some(icon) = segment.icon {
        let at = pos2(x, rect.center().y - ICON_PT / 2.0);
        icons::image(ui.ctx(), icon, ICON_PT)
            .tint(ink)
            .paint_at(ui, Rect::from_min_size(at, Vec2::splat(ICON_PT)));
        x += ICON_PT + GAP;
    }
    if let Some(galley) = laid.galley {
        let y = rect.center().y - galley.size().y / 2.0;
        ui.painter()
            .galley_with_override_text_color(pos2(x, y), galley, ink);
    }
    focus_ring(ui, response, CONTROL_RADIUS);
}

/// Arrow keys move the focus to the neighbouring segment, wrapping around.
fn move_focus(ui: &Ui, responses: &[Response]) {
    let Some(focused) = responses.iter().position(Response::has_focus) else {
        return;
    };
    let filter = EventFilter {
        horizontal_arrows: true,
        vertical_arrows: true,
        ..EventFilter::default()
    };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(responses[focused].id, filter));
    let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let count = responses.len();
    let step = if pressed(Key::ArrowRight) || pressed(Key::ArrowDown) {
        1
    } else if pressed(Key::ArrowLeft) || pressed(Key::ArrowUp) {
        count - 1
    } else {
        return;
    };
    responses[(focused + step) % count].request_focus();
}
