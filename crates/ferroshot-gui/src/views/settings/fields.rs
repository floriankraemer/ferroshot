//! Rows that pick a folder or name files, shared by the save and recording pages.

use super::rows::Row;
use crate::action::Action;
use crate::icons::Icon;
use crate::theme::CONTROL_HEIGHT;
use crate::views::widgets::Button;
use egui::{Align2, TextEdit, Ui, vec2};
use ferroshot_app::i18n::t;
use std::path::Path;

/// The folder is named below the label, so that a long path can wrap.
pub fn folder_row(ui: &mut Ui, label: &str, dir: &Path, pick: Action, actions: &mut Vec<Action>) {
    let dir = dir.display().to_string();
    let width = ui.spacing().combo_width;
    Row::new(label).help(dir.as_str()).show(ui, width, |ui, _| {
        let button = Button::new(t("save.choose_folder")).icon(Icon::OpenFolder);
        if ui.add(button).clicked() {
            actions.push(pick);
        }
    });
}

/// A file name template, with what it currently produces below the label.
pub fn template_row(ui: &mut Ui, label: &str, template: &mut String, preview: &str) {
    let help = format!("{}: {preview}", t("save.preview"));
    let width = ui.spacing().combo_width;
    Row::new(label)
        .help(help.as_str())
        .show(ui, width, |ui, name| {
            let width = width.min(ui.available_width());
            let field = TextEdit::singleline(template)
                .desired_width(width)
                .min_size(vec2(width, CONTROL_HEIGHT))
                .align(Align2::LEFT_CENTER);
            ui.add(field).labelled_by(name);
        });
}
