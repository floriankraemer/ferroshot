// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Zoom out and in, fit and actual size, at the start of the action bar.

use super::EditorViewState;
use crate::icons::Icon;
use crate::theme::CONTROL_HEIGHT;
use crate::views::widgets::{Button, Kind};
use egui::{Label, Ui, vec2};
use ferroshot_app::i18n::{t, tr};

/// Wide enough for any percentage, so the buttons after it do not move.
const PERCENT_WIDTH: f32 = 44.0;

pub fn show(ui: &mut Ui, state: &mut EditorViewState) {
    let anchor = state.canvas_size() / 2.0;
    if ui
        .add(Button::icon_only(Icon::ZOOM_OUT, t("editor.zoom_out")))
        .clicked()
    {
        state.view.step(false, anchor);
    }
    let percent = (state.view.zoom() * 100.0).round().to_string();
    let percent = tr("editor.zoom_percent", &[("n", &percent)]);
    ui.add_sized(vec2(PERCENT_WIDTH, CONTROL_HEIGHT), Label::new(percent));
    if ui
        .add(Button::icon_only(Icon::ZOOM_IN, t("editor.zoom_in")))
        .clicked()
    {
        state.view.step(true, anchor);
    }
    let fit = Button::icon_only(Icon::FIT, t("editor.zoom_fit")).selected(state.view.is_fit());
    if ui.add(fit).clicked() {
        state.view.fit_window();
    }
    let hundred = tr("editor.zoom_percent", &[("n", "100")]);
    let actual = Button::new(&hundred)
        .kind(Kind::Ghost)
        .hint(t("editor.zoom_actual"));
    if ui.add(actual).clicked() {
        state.view.zoom_to(1.0, anchor);
    }
}
