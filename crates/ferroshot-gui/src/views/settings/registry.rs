// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Every option group; pages and search both derive from [`GROUPS`].

use super::group::Group;
use super::{appearance, audio, capture, effects, general, recording, save, shortcuts};

pub const GROUPS: [&Group; 14] = [
    &general::LAUNCH,
    &general::AFTER,
    &save::OUTPUT,
    &save::FORMAT,
    &capture::TRIGGER,
    &capture::CONTENT,
    &recording::VIDEO,
    &audio::AUDIO,
    &effects::CURSOR,
    &effects::KEYS,
    &shortcuts::GLOBAL,
    &shortcuts::WINDOW,
    &appearance::INTERFACE,
    &appearance::THEME,
];
