// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::views::main_window::tests::{harness, model};
use egui_kittest::kittest::Queryable;

fn model_in(state: RecordingState) -> Model<'static> {
    let mut model = model();
    model.recording.state = state;
    model
}

fn raised_by(model: Model<'static>, key: &'static str) -> Vec<Action> {
    let mut harness = harness(model);
    harness.get_by_label(t(key)).click();
    harness.run();
    harness.state().raised.clone()
}

#[test]
fn a_screenshot_countdown_can_be_cancelled() {
    let counting = Model {
        countdown: Some(3),
        ..model()
    };
    let text = tn("state.counting_down", 3, &[]);
    harness(counting).get_by_label(&text);
    let counting = Model {
        countdown: Some(3),
        ..model()
    };
    assert_eq!(raised_by(counting, "cmd.cancel"), vec![Action::Cancel]);
}

#[test]
fn a_recording_that_has_not_started_can_be_called_off() {
    let text = tn("record.starts_in", 3, &[]);
    harness(model_in(RecordingState::CountingDown)).get_by_label(&text);
    let toggle = vec![Action::Record(RecordAction::Toggle)];
    for state in [RecordingState::CountingDown, RecordingState::Starting] {
        assert_eq!(raised_by(model_in(state), "cmd.cancel"), toggle);
    }
}

#[test]
fn a_running_recording_can_be_paused_stopped_and_hide_its_keys() {
    let controls = [
        ("record.pause", RecordAction::TogglePause),
        ("record.stop", RecordAction::Toggle),
        ("record.hide_keys", RecordAction::ToggleKeys),
    ];
    for (key, action) in controls {
        let raised = raised_by(model_in(RecordingState::Recording), key);
        assert_eq!(raised, vec![Action::Record(action)]);
    }
}

#[test]
fn a_paused_recording_shows_the_time_and_can_be_resumed() {
    let status = tr("record.paused", &[("time", "01:05")]);
    harness(model_in(RecordingState::Paused)).get_by_label(&status);
    let raised = raised_by(model_in(RecordingState::Paused), "record.resume");
    assert_eq!(raised, vec![Action::Record(RecordAction::TogglePause)]);
}

#[test]
fn saving_and_exporting_offer_no_controls() {
    for state in [RecordingState::Saving, RecordingState::Exporting] {
        let harness = harness(model_in(state));
        for key in ["cmd.cancel", "record.stop", "record.pause"] {
            assert!(harness.query_by_label(t(key)).is_none(), "{state:?} {key}");
        }
    }
}

#[test]
fn hours_appear_only_when_there_are_any() {
    assert_eq!(clock_text(Duration::from_secs(5)), "00:05");
    assert_eq!(clock_text(Duration::from_secs(3725)), "1:02:05");
}
