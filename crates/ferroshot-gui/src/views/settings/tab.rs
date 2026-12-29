// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use crate::icons::Icon;
use ferroshot_app::i18n::t;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Tab {
    General,
    Save,
    Capture,
    Recording,
    Effects,
    Shortcuts,
    Appearance,
}

impl Tab {
    pub const ALL: [Tab; 7] = [
        Self::General,
        Self::Save,
        Self::Capture,
        Self::Recording,
        Self::Effects,
        Self::Shortcuts,
        Self::Appearance,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => t("settings.general"),
            Self::Save => t("cmd.save"),
            Self::Capture => t("settings.capture"),
            Self::Recording => t("record.title"),
            Self::Effects => t("record.settings.effects_mode"),
            Self::Shortcuts => t("settings.shortcuts"),
            Self::Appearance => t("appearance.title"),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::General => Icon::SETTINGS,
            Self::Save => Icon::SAVE,
            Self::Capture => Icon::CAMERA,
            Self::Recording => Icon::VIDEO,
            Self::Effects => Icon::ON_CLICK,
            Self::Shortcuts => Icon::KEYBOARD,
            Self::Appearance => Icon::PALETTE,
        }
    }
}
