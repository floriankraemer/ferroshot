// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The export window of a layer recording: watch the preview, style the effects, write the new video.

use super::CONTENT_PADDING;
use super::effects_preview::EffectsPreview;
use super::settings::{rows, style};
use crate::action::{Action, ExportAction};
use crate::icons::Icon;
use crate::theme::{self, CONTROL_HEIGHT};
use crate::views::widgets::{Button, Kind, toggle};
use egui::{
    Align, CentralPanel, Context, Frame, Label, Layout, Margin, Panel, ProgressBar, RichText,
    ScrollArea, Spinner, Ui, ViewportBuilder, ViewportId, vec2,
};
use ferroshot_app::i18n::{t, tr};
use ferroshot_core::settings::recording::RecordingSettings;
use std::path::PathBuf;

const WINDOW_SIZE: [f32; 2] = [960.0, 640.0];
const MIN_WINDOW_SIZE: [f32; 2] = [480.0, 480.0];
/// From this window width the controls sit beside the preview instead of below it.
const BESIDE_WIDTH: f32 = 680.0;
/// From this window width the controls get their full width.
const ROOMY_WIDTH: f32 = 860.0;
const CONTROLS_WIDTHS: [f32; 2] = [320.0, 360.0];
const SLIDER_WIDTH: f32 = 96.0;
/// The preview above the controls leaves them room to scroll.
const STACKED_PREVIEW_HEIGHT: f32 = 160.0;
const ASPECT: f32 = 16.0 / 9.0;
/// Below this width the buttons of the footer get a row of their own.
const ONE_LINE_FOOTER: f32 = 700.0;
const PROGRESS_WIDTH: f32 = 240.0;
const SPINNER: f32 = 16.0;
const SCROLL_BAR_ROOM: f32 = 12.0;

pub struct ExportView {
    pub video: PathBuf,
    pub project: PathBuf,
    /// The style of this export; changing it leaves the settings alone.
    pub style: RecordingSettings,
    /// Only ever set by the user.
    pub delete_project: bool,
    preview: EffectsPreview,
}

impl ExportView {
    pub fn new(video: PathBuf, project: PathBuf, style: RecordingSettings) -> Self {
        Self {
            video,
            project,
            style,
            delete_project: false,
            preview: EffectsPreview::default(),
        }
    }

    /// The window as its own native window. `progress` is set while an export runs.
    pub fn show(&mut self, ctx: &Context, progress: Option<f32>) -> Vec<Action> {
        let builder = ViewportBuilder::default()
            .with_title(t("record.export.title"))
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE);
        ctx.show_viewport_immediate(ViewportId::from_hash_of("export"), builder, |ui, _| {
            let mut actions = self.content(ui, progress);
            if ui.input(|input| input.viewport().close_requested()) {
                actions.push(Action::Export(ExportAction::Close));
            }
            actions
        })
    }

    pub fn content(&mut self, ui: &mut Ui, progress: Option<f32>) -> Vec<Action> {
        let mut actions = Vec::new();
        let width = ui.available_width();
        let colors = theme::colors(ui.ctx());
        let margin = Margin::same(CONTENT_PADDING);
        let panel = Frame::new().fill(colors.panel).inner_margin(margin);
        let page = Frame::new().fill(colors.bg).inner_margin(margin);
        let editable = progress.is_none();
        Panel::bottom("export-footer")
            .frame(panel)
            .show(ui, |ui| self.footer(ui, progress, &mut actions));
        if width < BESIDE_WIDTH {
            CentralPanel::default().frame(page).show(ui, |ui| {
                self.sample(ui, STACKED_PREVIEW_HEIGHT);
                self.controls(ui, editable);
            });
            return actions;
        }
        let [narrow, roomy] = CONTROLS_WIDTHS;
        let controls = if width < ROOMY_WIDTH { narrow } else { roomy };
        Panel::right("export-controls")
            .resizable(false)
            .exact_size(controls)
            .frame(panel)
            .show(ui, |ui| self.controls(ui, editable));
        CentralPanel::default()
            .frame(page)
            .show(ui, |ui| self.sample(ui, f32::INFINITY));
        actions
    }

    /// The file and the looping preview, as large as the room and 16 to 9 allow.
    fn sample(&mut self, ui: &mut Ui, max_height: f32) {
        let name = self.video.file_name().unwrap_or(self.video.as_os_str());
        ui.add(Label::new(name.to_string_lossy()).truncate());
        ui.add(Label::new(RichText::new(t("record.export.hint")).small().weak()).wrap());
        let room = ui.available_size();
        let height = (room.x / ASPECT).min(room.y).min(max_height).max(0.0);
        let size = vec2(height * ASPECT, height);
        if max_height.is_infinite() {
            ui.add_space((room.y - height) / 2.0);
        }
        ui.vertical_centered(|ui| {
            ui.allocate_ui(size, |ui| {
                let style = &self.style;
                self.preview.show(ui, style.cursor, style.keys, size.y);
            });
        });
    }

    fn controls(&mut self, ui: &mut Ui, editable: bool) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let spacing = ui.spacing_mut();
            spacing.slider_width = SLIDER_WIDTH;
            // Lists take a line of their own under their name.
            spacing.combo_width = f32::INFINITY;
            ui.set_max_width(ui.available_width() - SCROLL_BAR_ROOM);
            ui.add_enabled_ui(editable, |ui| self.effects(ui));
        });
    }

    fn effects(&mut self, ui: &mut Ui) {
        rows::group(ui, t("record.settings.cursor"), |ui| {
            style::cursor_rows(ui, &mut self.style.cursor, true);
            rows::info(ui, t("record.export.sound_fixed"));
        });
        rows::group(ui, t("record.settings.keys"), |ui| {
            style::show_keys(ui, &mut self.style.keys, true);
            style::key_rows(ui, &mut self.style.keys, true);
        });
    }

    fn footer(&mut self, ui: &mut Ui, progress: Option<f32>, actions: &mut Vec<Action>) {
        let ready = progress.is_none();
        if ui.available_width() >= ONE_LINE_FOOTER {
            ui.horizontal(|ui| {
                self.status(ui, progress);
                buttons(ui, ready, actions);
            });
            return;
        }
        ui.horizontal(|ui| {
            ui.set_min_height(CONTROL_HEIGHT);
            self.status(ui, progress);
        });
        ui.horizontal(|ui| buttons(ui, ready, actions));
    }

    /// What happens to the project file, or how far the running export is.
    fn status(&mut self, ui: &mut Ui, progress: Option<f32>) {
        let Some(done) = progress else {
            let name = t("record.export.delete_project");
            toggle(ui, &mut self.delete_project, name);
            ui.label(name);
            return;
        };
        ui.add(Spinner::new().size(SPINNER));
        let percent = format!("{:.0}", done * 100.0);
        ui.label(tr("record.exporting", &[("n", &percent)]));
        let width = PROGRESS_WIDTH.min(ui.available_width());
        let fill = theme::colors(ui.ctx()).accent;
        let bar = ProgressBar::new(done)
            .desired_width(width)
            .desired_height(8.0)
            .fill(fill);
        ui.add(bar);
    }
}

/// Right-aligned in what the row has left, Export last.
fn buttons(ui: &mut Ui, ready: bool, actions: &mut Vec<Action>) {
    let size = vec2(ui.available_width(), CONTROL_HEIGHT);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        let export = Button::new(t("record.export.export"))
            .icon(Icon::FILM)
            .kind(Kind::Primary);
        if ui.add_enabled(ready, export).clicked() {
            actions.push(Action::Export(ExportAction::Start));
        }
        if ui.add(Button::new(t("button.close"))).clicked() {
            actions.push(Action::Export(ExportAction::Close));
        }
    });
}

#[cfg(test)]
mod tests;
