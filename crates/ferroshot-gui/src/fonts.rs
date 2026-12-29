// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Which of the fonts for Chinese and Japanese a language needs.

use egui::Context;
use egui_theme::fonts::{self, Cjk};
use ferroshot_app::i18n::Language;

pub fn apply(ctx: &Context, cjk: Option<Language>) {
    fonts::apply(ctx, cjk.map(script));
}

fn script(language: Language) -> Cjk {
    match language {
        Language::Ja => Cjk::Japanese,
        _ => Cjk::SimplifiedChinese,
    }
}
