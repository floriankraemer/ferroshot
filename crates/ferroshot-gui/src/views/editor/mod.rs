// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The annotation editor view: tool rail, properties strip and zoomable canvas with the live preview
//! of the tool gestures.
//! All state that matters lives in `ferroshot_app::editor::Editor`; this module maps pointer, keyboard
//! and wheel input onto it and draws the result.

mod canvas;
mod crop;
mod paint;
mod properties;
mod rail;
mod style_controls;
mod text_entry;
mod textures;
mod viewport;
pub mod zoom;

use crate::action::Action;
use crate::command::Keymap;
use egui::{CentralPanel, Frame, Pos2, Rect, Ui, Vec2};
use ferroshot_app::editor::Editor;
use ferroshot_app::region::RegionSelector;
use text_entry::TextEntry;
use textures::TextureCache;
use viewport::{Projection, View};

/// View-only state of one editor. Create a new one whenever the `Editor` is replaced: the view, text
/// entry and crop belong to one image.
pub struct EditorViewState {
    view: View,
    textures: TextureCache,
    text: Option<TextEntry>,
    crop: Option<RegionSelector>,
    projection: Projection,
    canvas_size: Vec2,
}

impl EditorViewState {
    pub fn new() -> Self {
        Self {
            view: View::default(),
            textures: TextureCache::default(),
            text: None,
            crop: None,
            projection: Projection {
                origin: Pos2::ZERO,
                zoom: 1.0,
            },
            canvas_size: Vec2::ZERO,
        }
    }

    /// Lets go of the handle of the pending crop, so a cancelled crop does not come back.
    pub fn drop_crop_drag(&mut self) {
        self.crop = None;
    }

    fn remember(&mut self, projection: Projection, canvas_size: Vec2) {
        self.projection = projection;
        self.canvas_size = canvas_size;
    }

    fn canvas_size(&self) -> Vec2 {
        self.canvas_size
    }

    fn image_area(&self, proj: &Projection, editor: &Editor) -> Rect {
        let (w, h) = editor.base().dimensions();
        proj.rect_to_screen(&ferroshot_core::geometry::Rect::new(0, 0, w, h))
    }

    #[cfg(test)]
    fn first_texture_id(&self) -> Option<egui::TextureId> {
        self.textures.first_id()
    }

    #[cfg(test)]
    fn screen_of(&self, x: f32, y: f32) -> Pos2 {
        self.projection
            .to_screen(ferroshot_core::annotate::Point2 { x, y })
    }
}

impl Default for EditorViewState {
    fn default() -> Self {
        Self::new()
    }
}

/// Draws the editor into `ui` and returns what the user asked the app to do.
pub fn show(
    ui: &mut Ui,
    editor: &mut Editor,
    state: &mut EditorViewState,
    keymap: &Keymap,
) -> Vec<Action> {
    let mut actions = Vec::new();
    rail::show(ui, editor, keymap);
    properties::show(ui, editor, keymap, &mut actions);
    let colors = crate::theme::colors(ui.ctx());
    CentralPanel::default()
        .frame(Frame::NONE.fill(colors.bg))
        .show(ui, |ui| canvas::show(ui, editor, state));
    actions
}

#[cfg(test)]
mod tests;
