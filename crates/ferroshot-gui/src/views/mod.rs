//! One module per screen region. Each renders state and returns the `Action`s the user raised.

use crate::command::Command;
use crate::icons::Icon;
use ferroshot_app::mode::ModeChoice;

pub use ferroshot_gui::views::widgets::{self, CONTENT_PADDING};

pub mod action_bar;
pub mod capture_bar;
pub mod click_catcher;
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
        ModeChoice::FullScreen => Icon::FullScreen,
        ModeChoice::CurrentMonitor => Icon::Monitor,
        ModeChoice::ActiveWindow => Icon::AppWindow,
        ModeChoice::WindowUnderCursor => Icon::WindowPointer,
        ModeChoice::Region => Icon::Region,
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
