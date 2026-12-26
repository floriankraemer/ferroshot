//! What the window shows while something is under way: a countdown, or a recording from its start
//! to the finished file.

use super::model::{Model, bar_frame};
use super::widgets::{Button, Kind as Look, Side, corner_brackets, fit_row, kbd, mode_diagram};
use super::{CONTENT_PADDING, mode_icon};
use crate::action::{Action, RecordAction};
use crate::command::Command;
use crate::icons::{self, Icon};
use crate::theme::{self, CONTROL_HEIGHT, GAP, SMALL_TEXT_SIZE};
use egui::{
    Align, CentralPanel, Color32, FontId, Frame, Label, Layout, Panel, ProgressBar, Rect, RichText,
    Sense, Ui, UiBuilder, Vec2, pos2, vec2,
};
use ferroshot_app::i18n::{t, tn, tr};
use ferroshot_app::recording::RecordingState;
use std::f32::consts::TAU;
use std::time::Duration;

const STATUS_SIZE: f32 = 16.0;
const HEADING_SIZE: f32 = 20.0;
const COUNT_SIZE: f32 = 72.0;
const FINDER_WIDTH: f32 = 440.0;
const FINDER_MARGIN: egui::Vec2 = vec2(40.0, 32.0);
const DIAGRAM_WIDTH: f32 = 180.0;
const TONE_LINE: f32 = 3.0;
const PROGRESS_WIDTH: f32 = 320.0;
/// Labels of the recording controls go in this order: the key display, then pause.
const DROP_LEVELS: usize = 2;
/// How often the moving pictures are redrawn, while they are on screen.
const ANIMATION_FRAME: Duration = Duration::from_millis(33);
const SPIN_SECS: f64 = 1.0;
const PULSE_SECS: f64 = 1.6;
const PULSE_LOW: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// A screenshot that is waiting out its delay.
    Countdown(u64),
    Recording(RecordingState),
}

impl Stage {
    pub fn of(model: &Model<'_>) -> Option<Self> {
        if model.recording.state != RecordingState::Idle {
            return Some(Self::Recording(model.recording.state));
        }
        model.countdown.map(Self::Countdown)
    }
}

pub fn show(ui: &mut Ui, stage: Stage, model: &Model<'_>) -> Vec<Action> {
    let colors = theme::colors(ui.ctx());
    let (tone, tint) = match stage {
        Stage::Countdown(_) | Stage::Recording(RecordingState::Exporting) => {
            (colors.accent, colors.panel)
        }
        Stage::Recording(RecordingState::Paused) => (colors.warning, colors.panel),
        Stage::Recording(RecordingState::Recording) => (colors.error, colors.record_tint),
        Stage::Recording(_) => (colors.error, colors.panel),
    };
    let mut actions = Vec::new();
    Panel::top("stage").frame(bar_frame(tint)).show(ui, |ui| {
        let line = ui.max_rect().expand(f32::from(CONTENT_PADDING));
        let line = Rect::from_min_size(line.min, vec2(line.width(), TONE_LINE));
        ui.painter().with_clip_rect(line).rect_filled(line, 0, tone);
        bar(ui, stage, model, tone, &mut actions);
    });
    CentralPanel::default()
        .frame(Frame::NONE.fill(colors.bg))
        .show(ui, |ui| finder(ui, stage, model, tone));
    actions
}

fn seconds_left(remaining: Duration) -> u64 {
    remaining.as_millis().div_ceil(1000) as u64
}

fn clock_text(elapsed: Duration) -> String {
    let secs = elapsed.as_secs();
    let (hours, minutes, seconds) = (secs / 3600, secs / 60 % 60, secs % 60);
    if hours > 0 {
        return format!("{hours}:{minutes:02}:{seconds:02}");
    }
    format!("{minutes:02}:{seconds:02}")
}

fn percent(model: &Model<'_>) -> String {
    (model.recording.export_progress * 100.0)
        .round()
        .to_string()
}

fn status_text(stage: Stage, model: &Model<'_>) -> String {
    let time = clock_text(model.recording.elapsed);
    let Stage::Recording(state) = stage else {
        let Stage::Countdown(secs) = stage else {
            return String::new();
        };
        return tn("state.counting_down", secs, &[]);
    };
    match state {
        RecordingState::Idle => String::new(),
        RecordingState::CountingDown => tn(
            "record.starts_in",
            seconds_left(model.recording.remaining),
            &[],
        ),
        RecordingState::Starting => t("record.starting").to_owned(),
        RecordingState::Recording => tr("record.recording", &[("time", &time)]),
        RecordingState::Paused => tr("record.paused", &[("time", &time)]),
        RecordingState::Saving => t("record.saving").to_owned(),
        RecordingState::Exporting => tr("record.exporting", &[("n", &percent(model))]),
    }
}

/// The picture in front of the status; recording has a red dot.
fn status_icon(stage: Stage) -> Option<Icon> {
    let Stage::Recording(state) = stage else {
        return Some(Icon::Timer);
    };
    match state {
        RecordingState::CountingDown => Some(Icon::Timer),
        RecordingState::Starting | RecordingState::Saving => Some(Icon::Loading),
        RecordingState::Paused => Some(Icon::Pause),
        RecordingState::Exporting => Some(Icon::Film),
        RecordingState::Recording | RecordingState::Idle => None,
    }
}

/// Where in a cycle of `secs` an animation is, from 0 to 1. Asks for the next frame only while there
/// is one to see.
fn cycle(ui: &Ui, secs: f64) -> f32 {
    let (time, minimized) = ui.input(|i| (i.time, i.viewport().minimized == Some(true)));
    if ui.is_sizing_pass() || minimized {
        return 0.0;
    }
    ui.ctx().request_repaint_after(ANIMATION_FRAME);
    (time / secs).fract() as f32
}

fn icon(ui: &mut Ui, icon: Icon, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let colour = theme::colors(ui.ctx()).text;
    let mut image = icons::image(ui.ctx(), icon, size).tint(colour);
    if icon == Icon::Loading {
        let angle = cycle(ui, SPIN_SECS) * TAU;
        image = image.rotate(angle, Vec2::splat(0.5));
    }
    image.paint_at(ui, rect);
}

fn pulsing_dot(ui: &mut Ui, tone: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
    let swing = (cycle(ui, PULSE_SECS) * TAU).cos() / 2.0 + 0.5;
    let alpha = PULSE_LOW + (1.0 - PULSE_LOW) * swing;
    ui.painter()
        .circle_filled(rect.center(), 6.0, tone.gamma_multiply(alpha));
}

fn status(ui: &mut Ui, stage: Stage, model: &Model<'_>, tone: Color32) {
    match status_icon(stage) {
        Some(picture) => icon(ui, picture, 20.0),
        None => pulsing_dot(ui, tone),
    }
    ui.label(
        RichText::new(status_text(stage, model))
            .size(STATUS_SIZE)
            .strong(),
    );
}

fn bar(ui: &mut Ui, stage: Stage, model: &Model<'_>, tone: Color32, actions: &mut Vec<Action>) {
    fit_row(ui, DROP_LEVELS, |ui, level, side| match side {
        Side::Start => {
            status(ui, stage, model, tone);
            if stage == Stage::Recording(RecordingState::Exporting) {
                let bar = ProgressBar::new(model.recording.export_progress)
                    .desired_width(PROGRESS_WIDTH / 2.0)
                    .desired_height(8.0)
                    .fill(tone);
                ui.add(bar);
            }
        }
        Side::End => controls(ui, stage, model, level, actions),
    });
}

fn controls(ui: &mut Ui, stage: Stage, model: &Model<'_>, level: usize, actions: &mut Vec<Action>) {
    let toggle = Action::Record(RecordAction::Toggle);
    let state = match stage {
        Stage::Countdown(_) => return cancel(ui, model, Command::Cancel, Action::Cancel, actions),
        Stage::Recording(state) => state,
    };
    match state {
        RecordingState::CountingDown | RecordingState::Starting => {
            cancel(ui, model, Command::RecordToggle, toggle, actions);
        }
        RecordingState::Recording | RecordingState::Paused => {
            running(ui, model, state, level, actions);
        }
        RecordingState::Idle | RecordingState::Saving | RecordingState::Exporting => {}
    }
}

struct Control<'a> {
    name: &'a str,
    icon: Icon,
    look: Look,
    command: Command,
    named: bool,
}

impl Control<'_> {
    fn show(self, ui: &mut Ui, model: &Model<'_>) -> bool {
        let shortcut = model.shortcut(ui, self.command);
        let button = Button::new(self.name)
            .text(self.named.then_some(self.name))
            .icon(self.icon)
            .kind(self.look);
        let button = if self.named {
            button
        } else {
            button.hint(self.name)
        };
        let button = match &shortcut {
            Some(shortcut) => button.shortcut(shortcut),
            None => button,
        };
        ui.add(button).clicked()
    }
}

fn cancel(
    ui: &mut Ui,
    model: &Model<'_>,
    command: Command,
    action: Action,
    actions: &mut Vec<Action>,
) {
    let control = Control {
        name: t("cmd.cancel"),
        icon: Icon::Cancel,
        look: Look::Normal,
        command,
        named: true,
    };
    if control.show(ui, model) {
        actions.push(action);
    }
}

fn running(
    ui: &mut Ui,
    model: &Model<'_>,
    state: RecordingState,
    level: usize,
    actions: &mut Vec<Action>,
) {
    let paused = state == RecordingState::Paused;
    let keys = model.recording.keys_visible.map(|visible| {
        let name = if visible {
            "record.hide_keys"
        } else {
            "record.show_keys"
        };
        let control = Control {
            name: t(name),
            icon: Icon::Keyboard,
            look: Look::Normal,
            command: Command::RecordKeys,
            named: level < 1,
        };
        (control, RecordAction::ToggleKeys)
    });
    let pause = Control {
        name: t(if paused {
            "record.resume"
        } else {
            "record.pause"
        }),
        icon: if paused { Icon::Play } else { Icon::Pause },
        look: Look::Normal,
        command: Command::RecordPause,
        named: level < 2,
    };
    let stop = Control {
        name: t("record.stop"),
        icon: Icon::StopCircle,
        look: Look::Danger,
        command: Command::RecordToggle,
        named: true,
    };
    let controls = [
        keys,
        Some((pause, RecordAction::TogglePause)),
        Some((stop, RecordAction::Toggle)),
    ];
    for (control, action) in controls.into_iter().flatten() {
        if control.show(ui, model) {
            actions.push(Action::Record(action));
        }
    }
}

/// The middle of the stage, framed by corner brackets.
fn finder(ui: &mut Ui, stage: Stage, model: &Model<'_>, tone: Color32) {
    let area = ui.available_rect_before_wrap();
    let width = area.width().min(FINDER_WIDTH);
    let inner = width - 2.0 * FINDER_MARGIN.x;
    let column = |ui: &mut Ui, at: Rect, sizing: bool| {
        let builder = UiBuilder::new()
            .id_salt(("finder", sizing))
            .max_rect(at)
            .layout(Layout::top_down(Align::Center));
        let builder = if sizing {
            builder.sizing_pass().invisible()
        } else {
            builder
        };
        let mut child = ui.new_child(builder);
        child.spacing_mut().item_spacing.y = 12.0;
        body(&mut child, stage, model, tone);
        child.min_rect().height()
    };
    let probe = Rect::from_min_size(area.min, vec2(inner, area.height()));
    let height = column(ui, probe, true);
    let size = vec2(width, height + 2.0 * FINDER_MARGIN.y);
    let frame = Rect::from_center_size(area.center(), size);
    corner_brackets(ui.painter(), frame, tone, 16.0, 8.0);
    column(ui, frame.shrink2(FINDER_MARGIN), false);
}

fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(HEADING_SIZE).strong());
}

fn big(ui: &mut Ui, text: String) {
    ui.label(RichText::new(text).size(COUNT_SIZE));
}

fn mode_name(model: &Model<'_>) -> &'static str {
    t(model.shown_mode().name_key(model.monitors()))
}

fn body(ui: &mut Ui, stage: Stage, model: &Model<'_>, tone: Color32) {
    let state = match stage {
        Stage::Countdown(secs) => return counting(ui, model, secs),
        Stage::Recording(state) => state,
    };
    match state {
        RecordingState::Idle => {}
        RecordingState::CountingDown => {
            counting(ui, model, seconds_left(model.recording.remaining));
        }
        RecordingState::Starting => picture(ui, model, tone),
        RecordingState::Recording | RecordingState::Paused => {
            picture(ui, model, tone);
            hotkeys(ui, model);
        }
        RecordingState::Saving => {
            icon(ui, Icon::Save, 20.0);
            heading(ui, t("record.saving"));
            target(ui, model);
        }
        RecordingState::Exporting => {
            big(ui, format!("{}%", percent(model)));
            target(ui, model);
        }
    }
}

/// The file that is being written.
fn target(ui: &mut Ui, model: &Model<'_>) {
    let Some(path) = &model.recording.target else {
        return;
    };
    let text = RichText::new(path.display().to_string()).weak();
    ui.add(Label::new(text).wrap());
}

fn picture(ui: &mut Ui, model: &Model<'_>, tone: Color32) {
    let monitors = model.monitors();
    mode_diagram(ui, model.shown_mode(), monitors, tone, DIAGRAM_WIDTH);
    heading(ui, mode_name(model));
}

fn counting(ui: &mut Ui, model: &Model<'_>, secs: u64) {
    big(ui, secs.to_string());
    let name = mode_name(model);
    let text = text_width(ui, name, theme::TEXT_SIZE);
    let size = vec2(16.0 + GAP + text, 20.0);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        icon(ui, mode_icon(model.shown_mode()), 16.0);
        ui.strong(name);
    });
}

fn text_width(ui: &Ui, text: &str, size: f32) -> f32 {
    let font = FontId::proportional(size);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, Color32::WHITE);
    galley.size().x
}

/// The hotkeys that work while the window is out of the way.
fn hotkeys(ui: &mut Ui, model: &Model<'_>) {
    let rows: Vec<(&str, &String)> = [
        ("command.record_toggle", "global_record_toggle"),
        ("command.record_pause", "global_record_pause"),
        ("command.record_keys", "global_record_keys"),
    ]
    .into_iter()
    .filter_map(|(title, id)| Some((t(title), model.hotkeys.get(id)?)))
    .collect();
    if rows.is_empty() {
        return;
    }
    ui.label(RichText::new(t("shortcut.global")).small().weak());
    let widest = |texts: &mut dyn Iterator<Item = f32>| texts.fold(0.0, f32::max);
    let names = widest(&mut rows.iter().map(|r| text_width(ui, r.0, theme::TEXT_SIZE)));
    let keys = widest(&mut rows.iter().map(|r| text_width(ui, r.1, SMALL_TEXT_SIZE)));
    let size = vec2(
        names + 16.0 + keys + 12.0,
        rows.len() as f32 * CONTROL_HEIGHT,
    );
    ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
        for (title, key) in rows {
            let (row, _) = ui.allocate_exact_size(vec2(size.x, 20.0), Sense::hover());
            key_row(ui, row, title, key, names);
        }
    });
}

fn key_row(ui: &mut Ui, row: Rect, title: &str, key: &str, names: f32) {
    let layout = Layout::left_to_right(Align::Center);
    let mut name = ui.new_child(UiBuilder::new().max_rect(row).layout(layout));
    name.label(title);
    let rest = Rect::from_min_max(pos2(row.left() + names + 16.0, row.top()), row.max);
    let mut chip = ui.new_child(UiBuilder::new().max_rect(rest).layout(layout));
    kbd(&mut chip, key);
}

#[cfg(test)]
mod tests;
