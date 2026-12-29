// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The settings window: what is on its pages. `egui_theme::settings` lays it out.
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
mod save;
mod shortcuts;
pub mod style;
mod tab;

use crate::action::Action;
use crate::views::effects_preview::EffectsPreview;
use egui::{Context, Ui, ViewportId};
pub use egui_theme::settings::rows;
use egui_theme::settings::{self, Catalog, PAGE_WIDTH, Page, Part, Texts};
use ferroshot_app::i18n::{t, tr};
use ferroshot_core::settings::Settings;
use ferroshot_core::settings::recording::RecordingSettings;
pub use group::RecordingInfo;
use group::{Form, Group, Typed};
use registry::GROUPS;
use std::path::PathBuf;
use tab::Tab;

/// The effects preview takes less of a low window.
const PREVIEW_HEIGHTS: [f32; 2] = [132.0, 176.0];
const LOW_WINDOW: f32 = 560.0;

pub struct SettingsView {
    draft: Settings,
    applied: Settings,
    navigation: settings::SettingsView<Tab>,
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
            navigation: settings::SettingsView::new(Tab::General),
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
        let builder = settings::window(t("settings.title"));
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
        if self.show_parts(ui, &mut actions) {
            actions.push(Action::CloseSettings);
        }
        if self.draft != self.applied {
            self.applied = self.draft.clone();
            actions.push(Action::ApplySettings);
        }
        actions
    }

    /// Returns whether the user asked to close the window.
    fn show_parts(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) -> bool {
        let pages = Tab::ALL.map(|tab| Page {
            id: tab,
            name: tab.label(),
            icon: tab.icon(),
        });
        let terms = GROUPS.map(Group::term_texts);
        let groups: Vec<_> = GROUPS.iter().zip(&terms).map(described).collect();
        let catalog = Catalog {
            texts: texts(),
            pages: &pages,
            groups: &groups,
        };
        let mut form = Form {
            settings: &mut self.draft,
            typed: &mut self.typed,
            actions,
            global_hotkeys: self.global_hotkeys,
            monitors: self.monitors,
            recording: &self.recording,
        };
        let preview = &mut self.preview;
        self.navigation.show(ui, &catalog, |ui, part| match part {
            Part::Header(Tab::Effects) => {
                sticky_preview(ui, preview, &form.settings.recording);
            }
            Part::Header(_) => {}
            Part::Group(index) => (GROUPS[index].show)(ui, &mut form),
        })
    }
}

fn described<'a>((group, terms): (&&Group, &'a Vec<&'a str>)) -> settings::Group<'a, Tab> {
    settings::Group {
        page: group.tab,
        title: t(group.title),
        terms,
    }
}

fn texts() -> Texts<'static> {
    Texts {
        search: t("settings.search"),
        clear_search: t("ui.clear_search"),
        nothing_found: t("settings.none"),
        applies_at_once: t("settings.autosave"),
        found: |page, group| {
            tr(
                "settings.search_group",
                &[("category", page), ("group", group)],
            )
        },
    }
}

/// The effects preview stays in view while the rows below it scroll.
fn sticky_preview(ui: &mut Ui, preview: &mut EffectsPreview, recording: &RecordingSettings) {
    let [low, high] = PREVIEW_HEIGHTS;
    let tall = ui.ctx().content_rect().height() >= LOW_WINDOW;
    let height = if tall { high } else { low };
    ui.scope(|ui| {
        ui.set_max_width(ui.available_width().min(PAGE_WIDTH));
        preview.show(ui, recording.cursor, recording.keys, height);
    });
    ui.separator();
}

#[cfg(test)]
mod tests;
