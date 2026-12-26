//! Shown while no capture is open: one card per capture mode. A click captures at once.

use super::model::Model;
use super::widgets::{Button, Kind as Look, corner_brackets, kbd, mode_diagram};
use super::{CONTENT_PADDING, mode_command};
use crate::action::{Action, ExportAction, RecordAction};
use crate::command::Command;
use crate::icons::Icon;
use crate::theme::{self, Colors, GAP, SMALL_TEXT_SIZE};
use egui::{
    Align, Color32, CornerRadius, FontId, Galley, Layout, Rect, Response, Role, ScrollArea, Sense,
    Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, text::LayoutJob, vec2,
};
use ferroshot_app::i18n::t;
use ferroshot_app::mode::ModeChoice;
use std::sync::Arc;

const MAX_ROW_WIDTH: f32 = 1080.0;
const DIAGRAM_WIDTH: f32 = 140.0;
const DIAGRAM_RATIO: f32 = 72.0 / 140.0;
const TITLE_SIZE: f32 = 20.0;
const KEYS_HEIGHT: f32 = 20.0;
const LINE_GAP: f32 = 4.0;
const SECTION_GAP: f32 = 16.0;
const BUTTON_HEIGHT: f32 = 32.0;

struct Card {
    mode: ModeChoice,
    name: Arc<Galley>,
    help: Arc<Galley>,
    keys: Vec<String>,
}

impl Card {
    fn of(ui: &Ui, model: &Model<'_>, mode: ModeChoice, width: f32) -> Self {
        let colors = theme::colors(ui.ctx());
        let recording = model.is_recording_kind();
        let text = |key, size, color| centred(ui, t(key), size, color, width);
        let help = match model.obstacle(mode).filter(|_| recording) {
            Some(obstacle) => obstacle.text_key(),
            None => mode.help_key(model.monitors(), recording),
        };
        Self {
            mode,
            name: text(
                mode.name_key(model.monitors()),
                theme::TEXT_SIZE,
                colors.text,
            ),
            help: text(help, SMALL_TEXT_SIZE, colors.dim),
            keys: keys(ui, model, mode),
        }
    }

    fn height(&self, inner: f32) -> f32 {
        let diagram = inner.min(DIAGRAM_WIDTH) * DIAGRAM_RATIO;
        let texts = self.name.size().y + LINE_GAP + self.help.size().y;
        diagram + 3.0 * LINE_GAP + texts + GAP + KEYS_HEIGHT + 2.0 * f32::from(CONTENT_PADDING)
    }
}

/// The last used card also shows the shortcut of the main action.
fn keys(ui: &Ui, model: &Model<'_>, mode: ModeChoice) -> Vec<String> {
    let last = mode == model.shown_mode();
    let recording = model.is_recording_kind();
    let main = if recording {
        Command::RecordToggle
    } else {
        Command::TakeScreenshot
    };
    let own = (!recording).then(|| mode_command(mode));
    [last.then_some(main), own]
        .into_iter()
        .flatten()
        .filter_map(|command| model.shortcut(ui, command))
        .collect()
}

fn centred(ui: &Ui, text: &str, size: f32, color: Color32, width: f32) -> Arc<Galley> {
    let wrapped = |width: f32| {
        let font = FontId::proportional(size);
        let mut job = LayoutJob::simple(text.to_owned(), font, color, width);
        job.halign = Align::Center;
        ui.painter().layout_job(job)
    };
    let full = wrapped(width);
    // Text without spaces, such as Japanese, breaks anywhere and would leave one character alone.
    if full.rows.len() < 2 || text.contains(' ') {
        return full;
    }
    wrapped(narrowest(width, |w| {
        wrapped(w).rows.len() <= full.rows.len()
    }))
}

/// The smallest width up to `width` that still `fits`, to the point.
fn narrowest(width: f32, fits: impl Fn(f32) -> bool) -> f32 {
    let (mut low, mut high) = (0.0, width);
    while high - low > 1.0 {
        let middle = (low + high) / 2.0;
        if fits(middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

pub fn show(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| content(ui, model, actions));
}

fn content(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let colors = theme::colors(ui.ctx());
    let area = ui.available_rect_before_wrap();
    let inner = area.width() - 2.0 * f32::from(CONTENT_PADDING);
    let recording = model.is_recording_kind();
    let modes: Vec<_> = ModeChoice::offered(model.monitors()).collect();
    let count = modes.len() as f32;
    let gap = if area.width() >= 960.0 { 12.0 } else { GAP };
    let row = inner.min(MAX_ROW_WIDTH);
    let width = ((row - gap * (count - 1.0)) / count).floor();
    let text_width = width - 2.0 * f32::from(CONTENT_PADDING);
    let cards: Vec<_> = modes
        .into_iter()
        .map(|mode| Card::of(ui, model, mode, text_width))
        .collect();
    let height = cards
        .iter()
        .map(|c| c.height(text_width))
        .fold(0.0, f32::max);
    let title_key = if recording {
        "launcher.title_record"
    } else {
        "launcher.title_screenshot"
    };
    let title = centred(ui, t(title_key), TITLE_SIZE, colors.text, inner);
    let extra = if recording {
        SECTION_GAP + BUTTON_HEIGHT
    } else {
        0.0
    };
    let total = title.size().y + SECTION_GAP + height + extra;
    let top = ((area.height() - total) / 2.0).max(f32::from(CONTENT_PADDING));
    ui.add_space(top);
    let (rect, response) =
        ui.allocate_exact_size(vec2(area.width(), title.size().y), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, t(title_key)));
    ui.painter()
        .galley(pos2(rect.center().x, rect.top()), title, colors.text);
    ui.add_space(SECTION_GAP - ui.spacing().item_spacing.y);
    let used = width * count + gap * (count - 1.0);
    let (strip, _) = ui.allocate_exact_size(vec2(area.width(), height), Sense::hover());
    let mut left = strip.center().x - used / 2.0;
    for card in cards {
        let rect = Rect::from_min_size(pos2(left, strip.top()), vec2(width, height));
        left += width + gap;
        show_card(ui, rect, card, model, actions);
    }
    if recording {
        ui.add_space(SECTION_GAP - ui.spacing().item_spacing.y);
        projects(ui, model, actions);
    }
}

fn show_card(ui: &mut Ui, rect: Rect, card: Card, model: &Model<'_>, actions: &mut Vec<Action>) {
    let recording = model.is_recording_kind();
    let obstacle = model.obstacle(card.mode).filter(|_| recording);
    let enabled = obstacle.is_none();
    let id = ui.scope_id().with(("card", card.mode.label_key()));
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    let name = t(card.mode.name_key(model.monitors()));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    let colors = theme::colors(ui.ctx());
    let tone = if recording {
        colors.error
    } else {
        colors.accent
    };
    paint_frame(ui, &response, &colors);
    if card.mode == model.shown_mode() {
        corner_brackets(ui.painter(), rect, tone, 16.0, 8.0);
    }
    if response.clicked() {
        if card.mode != model.shown_mode() {
            actions.push(Action::SetMode(card.mode));
        }
        actions.push(if recording {
            Action::Record(RecordAction::Toggle)
        } else {
            Action::TakeScreenshot
        });
    }
    paint_content(ui, rect, card, tone, model.monitors(), enabled);
    if let Some(obstacle) = obstacle {
        response.on_hover_text(t(obstacle.text_key()));
    }
}

fn paint_frame(ui: &Ui, response: &Response, colors: &Colors) {
    let lit = response.hovered() && response.enabled() || response.has_focus();
    let (fill, edge) = if lit {
        (colors.hi, colors.control)
    } else {
        (colors.panel, colors.border)
    };
    ui.painter().rect(
        response.rect,
        CornerRadius::same(theme::BOX_RADIUS),
        fill,
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            CornerRadius::same(theme::BOX_RADIUS + 2),
            Stroke::new(2.0, colors.accent),
            StrokeKind::Outside,
        );
    }
}

fn paint_content(
    ui: &mut Ui,
    rect: Rect,
    card: Card,
    tone: Color32,
    monitors: usize,
    enabled: bool,
) {
    let colors = theme::colors(ui.ctx());
    let inner = rect.shrink(f32::from(CONTENT_PADDING));
    let layout = Layout::top_down(Align::Center);
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(layout));
    if !enabled {
        child.disable();
    }
    let diagram = inner.width().min(DIAGRAM_WIDTH);
    mode_diagram(&mut child, card.mode, monitors, tone, diagram);
    let mut y = inner.top() + diagram * DIAGRAM_RATIO + 3.0 * LINE_GAP;
    for (galley, color) in [(card.name, colors.text), (card.help, colors.dim)] {
        let below = y + galley.size().y + LINE_GAP;
        child
            .painter()
            .galley(pos2(inner.center().x, y), galley, color);
        y = below;
    }
    paint_keys(&mut child, inner, &card.keys);
}

fn paint_keys(ui: &mut Ui, inner: Rect, keys: &[String]) {
    let font = FontId::proportional(SMALL_TEXT_SIZE);
    let chip = |key: &String| {
        let text = ui
            .painter()
            .layout_no_wrap(key.clone(), font.clone(), Color32::WHITE);
        text.size().x + 12.0
    };
    let gaps = LINE_GAP * keys.len().saturating_sub(1) as f32;
    let width = keys.iter().map(chip).sum::<f32>() + gaps;
    let row = Rect::from_min_size(
        pos2(inner.center().x - width / 2.0, inner.bottom() - KEYS_HEIGHT),
        vec2(width, KEYS_HEIGHT),
    );
    let layout = Layout::left_to_right(Align::Center);
    let mut row = ui.new_child(UiBuilder::new().max_rect(row).layout(layout));
    row.spacing_mut().item_spacing.x = LINE_GAP;
    for key in keys {
        kbd(&mut row, key);
    }
}

/// The ways back to an earlier recording, centred under the cards.
fn projects(ui: &mut Ui, model: &Model<'_>, actions: &mut Vec<Action>) {
    let shortcut = model.shortcut(ui, Command::OpenProject);
    let open = Button::new(t("record.open_project"))
        .icon(Icon::OpenFolder)
        .kind(Look::Ghost);
    let open = match &shortcut {
        Some(shortcut) => open.shortcut(shortcut),
        None => open,
    };
    let export = model.recording.exportable.then(|| {
        Button::new(t("record.open_export"))
            .icon(Icon::Film)
            .kind(Look::Ghost)
    });
    let width = open.width(ui) + export.as_ref().map_or(0.0, |b| GAP + b.width(ui));
    let indent = ((ui.available_width() - width) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(indent);
        if ui.add(open).clicked() {
            actions.push(Action::Export(ExportAction::Browse));
        }
        if export.is_some_and(|button| ui.add(button).clicked()) {
            actions.push(Action::Export(ExportAction::Open));
        }
    });
}
