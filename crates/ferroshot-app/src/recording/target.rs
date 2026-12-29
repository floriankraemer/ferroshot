// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! What a recording covers in each capture mode.

use crate::mode::is_interactive;
use ferroshot_core::capture::CaptureMode;
use ferroshot_record::{Capabilities, Target};

/// `None` when the user has to select the region first.
pub fn target_of(mode: &CaptureMode) -> Option<Target> {
    match mode {
        _ if is_interactive(mode) => None,
        CaptureMode::FullScreen => Some(Target::AllMonitors),
        CaptureMode::CurrentMonitor => Some(Target::CurrentMonitor),
        CaptureMode::Monitor(id) => Some(Target::Monitor(*id)),
        CaptureMode::ActiveWindow => Some(Target::ActiveWindow),
        CaptureMode::WindowUnderCursor => Some(Target::WindowUnderCursor),
        CaptureMode::Region(region) => Some(Target::Region(*region)),
    }
}

/// What keeps a capture mode from being recorded on this system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    /// Only whole monitors can be recorded, not a single window.
    NoSingleWindow,
    /// Only one monitor at a time can be recorded.
    SeveralMonitors,
}

impl Obstacle {
    pub fn text_key(self) -> &'static str {
        match self {
            Self::NoSingleWindow => "record.no_window_target",
            Self::SeveralMonitors => "record.error.several_monitors",
        }
    }
}

/// Tells before a recording starts that it would fail. `monitors` gives their number, if known, and
/// is only asked when it matters, because listing them is not free.
pub fn obstacle(
    mode: &CaptureMode,
    capabilities: Capabilities,
    monitors: impl FnOnce() -> Option<usize>,
) -> Option<Obstacle> {
    match mode {
        CaptureMode::ActiveWindow | CaptureMode::WindowUnderCursor
            if !capabilities.window_target =>
        {
            Some(Obstacle::NoSingleWindow)
        }
        CaptureMode::FullScreen if !capabilities.all_monitors => {
            (monitors() > Some(1)).then_some(Obstacle::SeveralMonitors)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode::ModeChoice;
    use ferroshot_core::geometry::Rect;

    #[test]
    fn every_capture_mode_has_its_own_target() {
        for (choice, target) in [
            (ModeChoice::FullScreen, Some(Target::AllMonitors)),
            (ModeChoice::CurrentMonitor, Some(Target::CurrentMonitor)),
            (ModeChoice::ActiveWindow, Some(Target::ActiveWindow)),
            (
                ModeChoice::WindowUnderCursor,
                Some(Target::WindowUnderCursor),
            ),
            (ModeChoice::Region, None),
        ] {
            assert_eq!(target_of(&choice.mode()), target);
        }
    }

    #[test]
    fn a_pinned_monitor_is_recorded_wherever_the_pointer_goes() {
        let target = target_of(&CaptureMode::Monitor(7));
        assert_eq!(target, Some(Target::Monitor(7)));
    }

    #[test]
    fn a_recorder_of_single_monitors_is_stopped_only_by_several() {
        let limited = Capabilities::default();
        let full = |monitors| obstacle(&CaptureMode::FullScreen, limited, || monitors);
        assert_eq!(full(Some(2)), Some(Obstacle::SeveralMonitors));
        assert_eq!(full(Some(1)), None);
        assert_eq!(full(None), None);
        let unasked = || panic!("the monitors are listed for nothing");
        let current = obstacle(&CaptureMode::CurrentMonitor, limited, unasked);
        assert_eq!(current, None);
        let window = obstacle(&CaptureMode::ActiveWindow, limited, unasked);
        assert_eq!(window, Some(Obstacle::NoSingleWindow));
    }

    #[test]
    fn a_recorder_that_can_do_everything_has_no_obstacle() {
        let able = Capabilities {
            window_target: true,
            all_monitors: true,
            ..Capabilities::default()
        };
        for choice in ModeChoice::ALL {
            let unasked = || panic!("the monitors are listed for nothing");
            assert_eq!(obstacle(&choice.mode(), able, unasked), None);
        }
    }

    #[test]
    fn every_obstacle_has_an_english_text() {
        for obstacle in [Obstacle::NoSingleWindow, Obstacle::SeveralMonitors] {
            let key = obstacle.text_key();
            assert_ne!(crate::i18n::t(key), key);
        }
    }

    #[test]
    fn a_region_that_is_already_known_is_not_asked_for() {
        let region = Rect::new(1, 2, 300, 200);
        let target = target_of(&CaptureMode::Region(region));
        assert_eq!(target, Some(Target::Region(region)));
    }
}
