//! The settings window: a list of pages on the left, grouped rows on the right.
//! Changes apply as they are made; the app stores them.

mod anchor;
mod appearance;
mod audio;
mod capture;
mod effects;
mod fields;
mod general;
mod group;
mod recording;
mod registry;
pub mod rows;
mod save;
mod shortcuts;
mod sidebar;
pub mod style;
mod tab;
mod themes;

use super::CONTENT_PADDING;
use crate::action::Action;
use crate::theme;
use crate::views::effects_preview::EffectsPreview;
use egui::{
    CentralPanel, Context, Frame, Key, Margin, Modifiers, Panel, Popup, RichText, ScrollArea, Ui,
    ViewportBuilder, ViewportId,
};
use ferroshot_app::i18n::{t, tr};
use ferroshot_core::settings::Settings;
pub use group::RecordingInfo;
use group::{Form, Group, Typed};
use registry::GROUPS;
use std::path::PathBuf;
use tab::Tab;

const WINDOW_SIZE: [f32; 2] = [960.0, 640.0];
const MIN_WINDOW_SIZE: [f32; 2] = [600.0, 420.0];

const SIDEBAR_WIDTH: f32 = 216.0;
const PAGE_WIDTH: f32 = 760.0;
const TITLE_GAP: f32 = 4.0;
const FIELD_WIDTH: f32 = 248.0;
const SLIDER_WIDTH: f32 = 140.0;
/// Room kept free on the right of a page for the scroll bar.
const SCROLL_BAR_ROOM: f32 = 12.0;
/// The effects preview takes less of a low window.
const PREVIEW_HEIGHTS: [f32; 2] = [132.0, 176.0];
const LOW_WINDOW: f32 = 560.0;

pub struct SettingsView {
    draft: Settings,
    applied: Settings,
    tab: Tab,
    query: String,
    typed: Typed,
    global_hotkeys: bool,
    monitors: usize,
    recording: RecordingInfo,
    preview: EffectsPreview,
}

impl SettingsView {
    /// `global_hotkeys` tells whether the session can deliver global hotkeys at all.
    pub fn new(settings: Settings, global_hotkeys: bool) -> Self {
        Self {
            typed: shortcuts::typed_from(&settings),
            applied: settings.clone(),
            draft: settings,
            tab: Tab::General,
            query: String::new(),
            global_hotkeys,
            monitors: 1,
            recording: RecordingInfo::default(),
            preview: EffectsPreview::default(),
        }
    }

    /// Decides what the capture modes are called.
    pub fn set_monitors(&mut self, monitors: usize) {
        self.monitors = monitors;
    }

    pub fn set_recording_info(&mut self, info: RecordingInfo) {
        self.recording = info;
    }

    pub fn set_recording_dir(&mut self, dir: PathBuf) {
        self.draft.recording.save_dir = dir;
    }

    pub fn settings(&self) -> &Settings {
        &self.draft
    }

    pub fn set_save_dir(&mut self, dir: PathBuf) {
        self.draft.save_dir = dir;
    }

    /// The window as its own native window.
    pub fn show(&mut self, ctx: &Context) -> Vec<Action> {
        let builder = ViewportBuilder::default()
            .with_title(t("settings.title"))
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE);
        ctx.show_viewport_immediate(ViewportId::from_hash_of("settings"), builder, |ui, _| {
            let mut actions = self.content(ui);
            if ui.input(|input| input.viewport().close_requested()) {
                actions.push(Action::CloseSettings);
            }
            actions
        })
    }

    pub fn content(&mut self, ui: &mut Ui) -> Vec<Action> {
        let mut actions = Vec::new();
        self.handle_escape(ui, &mut actions);
        let colors = theme::colors(ui.ctx());
        let margin = Margin::same(CONTENT_PADDING);
        Panel::left("settings-sidebar")
            .resizable(false)
            .exact_size(SIDEBAR_WIDTH)
            .frame(Frame::new().fill(colors.panel).inner_margin(margin))
            .show(ui, |ui| self.sidebar(ui));
        CentralPanel::default()
            .frame(Frame::new().fill(colors.bg).inner_margin(margin))
            .show(ui, |ui| self.page(ui, &mut actions));
        if self.draft != self.applied {
            self.applied = self.draft.clone();
            actions.push(Action::ApplySettings);
        }
        actions
    }

    fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    /// The groups to show: those the search finds across all tabs, else those of the selected tab.
    fn visible(&self) -> Vec<&'static Group> {
        let query = self.query.trim().to_lowercase();
        let wanted = |g: &&Group| {
            if self.searching() {
                g.matches(&query)
            } else {
                g.tab == self.tab
            }
        };
        GROUPS.into_iter().filter(wanted).collect()
    }

    fn page(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        rows::page_metrics(ui);
        if !self.searching() {
            ui.label(RichText::new(self.tab.label()).heading().strong());
            ui.add_space(TITLE_GAP);
            self.sticky_preview(ui);
        }
        let groups = self.visible();
        if groups.is_empty() {
            let none = RichText::new(t("settings.none")).weak();
            ui.vertical_centered(|ui| ui.label(none));
            return;
        }
        ScrollArea::vertical()
            .id_salt((self.tab, self.searching()))
            .auto_shrink(false)
            .show(ui, |ui| {
                let width = ui.available_width() - SCROLL_BAR_ROOM;
                ui.set_max_width(width.min(PAGE_WIDTH));
                self.groups(ui, &groups, actions);
            });
    }

    /// The effects preview stays in view while the rows below it scroll.
    fn sticky_preview(&mut self, ui: &mut Ui) {
        if self.tab != Tab::Effects {
            return;
        }
        let [low, high] = PREVIEW_HEIGHTS;
        let tall = ui.ctx().content_rect().height() >= LOW_WINDOW;
        let height = if tall { high } else { low };
        let recording = &self.draft.recording;
        ui.scope(|ui| {
            ui.set_max_width(ui.available_width().min(PAGE_WIDTH));
            self.preview
                .show(ui, recording.cursor, recording.keys, height);
        });
        ui.separator();
    }

    fn groups(&mut self, ui: &mut Ui, groups: &[&Group], actions: &mut Vec<Action>) {
        let searching = self.searching();
        let mut form = Form {
            settings: &mut self.draft,
            typed: &mut self.typed,
            actions,
            global_hotkeys: self.global_hotkeys,
            monitors: self.monitors,
            recording: &self.recording,
        };
        for group in groups {
            let heading = heading(group, searching);
            rows::group(ui, &heading, |ui| (group.show)(ui, &mut form));
        }
    }

    /// Esc closes an open list first, then empties the search, then closes the window.
    fn handle_escape(&mut self, ui: &Ui, actions: &mut Vec<Action>) {
        if Popup::is_any_open(ui.ctx())
            || !ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            return;
        }
        if self.searching() {
            self.query.clear();
        } else {
            actions.push(Action::CloseSettings);
        }
    }
}

/// The group title; in search results it reads "Tab › Group".
fn heading(group: &Group, searching: bool) -> String {
    if !searching {
        return t(group.title).to_owned();
    }
    let names = [("category", group.tab.label()), ("group", t(group.title))];
    tr("settings.search_group", &names)
}

#[cfg(test)]
mod tests;
