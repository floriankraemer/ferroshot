// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! What a notice looks like as a toast. One that names a folder offers to open it.

use crate::icons::Icon;
use egui_theme::toast::{self, Toast};
use ferroshot_app::i18n::t;
use ferroshot_app::workflow::{Level, Notice};
use std::path::PathBuf;

/// Hands back the folder the user asked to open.
pub type Toasts = toast::Toasts<PathBuf>;

pub fn toast(notice: Notice) -> Toast<PathBuf> {
    let level = match notice.level {
        Level::Info => toast::Level::Info,
        Level::Error => toast::Level::Error,
    };
    let toast = Toast::new(level, notice.text);
    match notice.folder {
        Some(folder) => toast.action(Icon::OPEN_FOLDER, t("cmd.open_folder"), folder),
        None => toast,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_notice_with_a_folder_offers_to_open_it() {
        let folder = PathBuf::from("/pictures");
        let notice = |folder| Notice {
            level: Level::Info,
            text: "Saved".into(),
            folder,
        };
        let plain = Toast::new(toast::Level::Info, "Saved");
        assert_eq!(toast(notice(None)), plain);
        let offer = plain.action(Icon::OPEN_FOLDER, t("cmd.open_folder"), folder.clone());
        assert_eq!(toast(notice(Some(folder))), offer);
    }
}
