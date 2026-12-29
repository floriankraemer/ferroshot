// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! UI-agnostic application layer: capture session, post-capture output, editor and region models,
//! hotkeys, single-instance guard, clipboard port and translations. No egui.

pub mod clipboard;
pub mod clock;
pub mod editor;
pub mod hotkey;
pub mod i18n;
pub mod instance;
pub mod launch;
pub mod mode;
pub mod monitor;
pub mod notice;
pub mod output;
pub mod recording;
pub mod region;
pub mod session;
pub mod workflow;

pub use clipboard::{ClipboardError, ClipboardSink};
pub use ferroshot_core::settings::AfterCapture;
pub use session::{CaptureRequest, Session, SessionEvent, State};
