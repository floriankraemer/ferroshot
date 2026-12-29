// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! One module per screen region. Each renders state and returns the `Action`s the user raised.

use crate::command::Command;
use crate::icons::Icon;
use ferroshot_app::mode::ModeChoice;

pub use egui_theme::widgets::{self, CONTENT_PADDING};

pub mod action_bar;
pub mod capture_bar;
pub mod click_catcher;
mod diagram;
pub mod editor;
pub mod effects_preview;
pub mod export;
pub mod launcher;
pub mod main_window;
pub mod model;
pub mod notifications;
pub mod overlay;
mod popovers;
pub mod selection;
pub mod settings;
pub mod stage;
pub mod tiles;

fn mode_icon(choice: ModeChoice) -> Icon {
    match choice {
        ModeChoice::FullScreen => Icon::FULL_SCREEN,
        ModeChoice::CurrentMonitor => Icon::MONITOR,
        ModeChoice::ActiveWindow => Icon::APP_WINDOW,
        ModeChoice::WindowUnderCursor => Icon::WINDOW_POINTER,
        ModeChoice::Region => Icon::REGION,
    }
}

/// The command that captures this mode at once.
fn mode_command(choice: ModeChoice) -> Command {
    match choice {
        ModeChoice::FullScreen => Command::CaptureFullScreen,
        ModeChoice::CurrentMonitor => Command::CaptureCurrentMonitor,
        ModeChoice::ActiveWindow => Command::CaptureActiveWindow,
        ModeChoice::WindowUnderCursor => Command::CaptureWindowUnderCursor,
        ModeChoice::Region => Command::CaptureRegion,
    }
}
