//! What the parts of the main window are drawn from.

use crate::action::{Kind, Options};
use crate::command::{Command, Keymap};
use egui::{Frame, Margin, Ui};
use ferroshot_app::mode::ModeChoice;
use ferroshot_app::recording::{Obstacle, RecordingState, obstacle};
use ferroshot_record::Capabilities;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

pub struct Model<'a> {
    pub kind: Kind,
    /// The stored capture mode, which one monitor may show as another.
    pub mode: ModeChoice,
    /// `None` when the system does not tell.
    pub monitor_count: Option<usize>,
    pub options: Options,
    pub recording: Recording,
    /// Seconds until the screenshot is taken.
    pub countdown: Option<u64>,
    /// The size of the capture that is open.
    pub capture: Option<(u32, u32)>,
    pub saved_file: bool,
    /// The image was copied a moment ago.
    pub copied: bool,
    pub keymap: &'a Keymap,
    /// The global hotkeys by command id; empty where the system delivers none.
    pub hotkeys: BTreeMap<String, String>,
}

pub struct Recording {
    pub state: RecordingState,
    /// `None` while not known yet.
    pub capabilities: Option<Capabilities>,
    pub elapsed: Duration,
    /// Until the recording starts.
    pub remaining: Duration,
    /// Whether the key display is visible; `None` when the settings show no keys.
    pub keys_visible: Option<bool>,
    pub export_progress: f32,
    /// The file being saved or exported.
    pub target: Option<PathBuf>,
    /// The last recording still has a project file to export from.
    pub exportable: bool,
}

impl Model<'_> {
    /// Which modes to offer and what to call them. An unknown count is taken as several: then
    /// no mode is missing, and "All monitors" is true for one monitor too.
    pub fn monitors(&self) -> usize {
        self.monitor_count.unwrap_or(2)
    }

    pub fn shown_mode(&self) -> ModeChoice {
        self.mode.shown(self.monitors())
    }

    pub fn is_recording_kind(&self) -> bool {
        self.kind == Kind::Recording
    }

    /// What keeps `mode` from being recorded here.
    pub fn obstacle(&self, mode: ModeChoice) -> Option<Obstacle> {
        let capabilities = self.recording.capabilities?;
        obstacle(&mode.mode(), capabilities, || self.monitor_count)
    }

    pub fn shortcut(&self, ui: &Ui, command: Command) -> Option<String> {
        self.keymap.text(ui.ctx(), command)
    }
}

/// The frame of a bar above or below the content.
pub fn bar_frame(fill: egui::Color32) -> Frame {
    Frame::NONE
        .fill(fill)
        .inner_margin(Margin::same(super::CONTENT_PADDING))
}
