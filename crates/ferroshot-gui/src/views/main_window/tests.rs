// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::action::{ExportAction, Kind, Options};
use crate::command::Keymap;
use crate::views::editor::EditorViewState;
use crate::views::model::Recording;
use crate::{fonts, theme};
use egui::accesskit::Toggled;
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable};
use ferroshot_app::editor::Tool;
use ferroshot_app::i18n::{self, Language, t};
use ferroshot_app::mode::ModeChoice;
use ferroshot_app::recording::RecordingState;
use ferroshot_record::Capabilities;
use image::RgbaImage;
use std::time::Duration;

pub struct Window {
    pub model: Model<'static>,
    pub editor: Option<Editor>,
    pub view: EditorViewState,
    pub raised: Vec<Action>,
}

fn able() -> Capabilities {
    Capabilities {
        window_target: true,
        all_monitors: true,
        ..Capabilities::default()
    }
}

pub fn model() -> Model<'static> {
    let keymap = Box::leak(Box::new(Keymap::resolve(&Default::default())));
    Model {
        kind: Kind::Screenshot,
        mode: ModeChoice::Region,
        monitor_count: Some(2),
        options: Options::of(&Default::default()),
        recording: Recording {
            state: RecordingState::Idle,
            capabilities: Some(able()),
            elapsed: Duration::from_secs(65),
            remaining: Duration::from_millis(2500),
            keys_visible: Some(true),
            export_progress: 0.4,
            target: Some("/home/me/Videos/Recording_20260718_101500.mp4".into()),
            exportable: true,
        },
        countdown: None,
        capture: None,
        saved_file: false,
        copied: false,
        keymap,
        hotkeys: crate::command::global_texts(&Default::default()),
    }
}

pub fn harness(model: Model<'static>) -> Harness<'static, Window> {
    let editor = model
        .capture
        .map(|(width, height)| Editor::new(RgbaImage::new(width, height)));
    let window = Window {
        model,
        editor,
        view: EditorViewState::new(),
        raised: Vec::new(),
    };
    let mut harness = Harness::builder()
        .with_size(egui::vec2(960.0, 640.0))
        .build_ui_state(
            |ui, w: &mut Window| {
                let editor = w.editor.as_mut();
                w.raised.extend(show(ui, &w.model, editor, &mut w.view));
            },
            window,
        );
    theme::apply(&harness.ctx, &theme::find(theme::DEFAULT_THEME));
    harness.run();
    harness
}

fn captured() -> Model<'static> {
    Model {
        capture: Some((320, 200)),
        ..model()
    }
}

fn click(harness: &mut Harness<'static, Window>, label: &str) {
    harness.get_by_label(label).click();
    harness.run();
}

#[test]
fn a_card_click_captures_at_once_in_that_mode() {
    for mode in ModeChoice::ALL {
        let mut harness = harness(model());
        click(&mut harness, t(mode.name_key(2)));
        let mut expected = vec![Action::SetMode(mode), Action::TakeScreenshot];
        expected.retain(|a| *a != Action::SetMode(ModeChoice::Region));
        assert_eq!(harness.state().raised, expected);
    }
}

#[test]
fn a_recording_card_records_that_mode() {
    for mode in ModeChoice::ALL {
        let mut harness = harness(Model {
            kind: Kind::Recording,
            ..model()
        });
        click(&mut harness, t(mode.name_key(2)));
        let record = Action::Record(crate::action::RecordAction::Toggle);
        let mut expected = vec![Action::SetMode(mode), record];
        expected.retain(|a| *a != Action::SetMode(ModeChoice::Region));
        assert_eq!(harness.state().raised, expected);
    }
}

#[test]
fn a_window_that_cannot_be_recorded_has_a_dead_card() {
    let mut without = Model {
        kind: Kind::Recording,
        ..model()
    };
    without.recording.capabilities = Some(Capabilities {
        window_target: false,
        ..able()
    });
    let harness = harness(without);
    let card = harness.get_by_label(t("mode.active_window"));
    assert!(card.accesskit_node().is_disabled());
}

fn single_monitor_recorder() -> Model<'static> {
    let mut model = Model {
        kind: Kind::Recording,
        mode: ModeChoice::FullScreen,
        ..model()
    };
    model.recording.capabilities = Some(Capabilities {
        all_monitors: false,
        ..able()
    });
    model
}

#[test]
fn a_recorder_of_single_monitors_has_a_dead_all_monitors_card() {
    let launcher = harness(single_monitor_recorder());
    let card = launcher.get_by_label(t("mode.all_monitors"));
    assert!(card.accesskit_node().is_disabled());
    let current = launcher.get_by_label(t("mode.current_monitor"));
    assert!(!current.accesskit_node().is_disabled());

    let editor = harness(Model {
        capture: Some((320, 200)),
        ..single_monitor_recorder()
    });
    let record = editor.get_by_label(t("record.record"));
    assert!(record.accesskit_node().is_disabled());
}

#[test]
fn an_unknown_monitor_count_offers_every_mode_and_refuses_none() {
    let launcher = harness(Model {
        monitor_count: None,
        ..single_monitor_recorder()
    });
    let card = launcher.get_by_label(t("mode.all_monitors"));
    assert!(!card.accesskit_node().is_disabled());
    launcher.get_by_label(t("mode.current_monitor"));
}

#[test]
fn one_monitor_offers_no_current_monitor() {
    let one = Model {
        monitor_count: Some(1),
        ..model()
    };
    let launcher = harness(one);
    assert!(launcher.query_by_label(t("mode.current_monitor")).is_none());
    assert!(launcher.query_by_label(t("mode.all_monitors")).is_none());
    launcher.get_by_label(t("mode.full_screen"));

    let stored = Model {
        monitor_count: Some(1),
        mode: ModeChoice::CurrentMonitor,
        ..captured()
    };
    let editor = harness(stored);
    assert!(editor.query_by_label(t("mode.current_monitor")).is_none());
    let full = editor.get_by_label(t("mode.full_screen"));
    assert_eq!(full.accesskit_node().toggled(), Some(Toggled::True));
    assert!(editor.state().raised.is_empty());
}

#[test]
fn several_monitors_offer_all_and_the_current_one() {
    let harness = harness(model());
    harness.get_by_label(t("mode.all_monitors"));
    harness.get_by_label(t("mode.current_monitor"));
}

#[test]
fn picking_a_segment_of_an_open_capture_only_selects() {
    let launcher = harness(model());
    assert!(launcher.query_by_label(t("capture.take_new")).is_none());
    let mut harness = harness(captured());
    click(&mut harness, t("mode.active_window"));
    let expected = vec![Action::SetMode(ModeChoice::ActiveWindow)];
    assert_eq!(harness.state().raised, expected);
}

#[test]
fn the_main_button_of_an_open_capture_leads_the_top_bar() {
    let kinds = [
        (Kind::Screenshot, "cmd.new_capture"),
        (Kind::Recording, "record.record"),
    ];
    for (kind, label) in kinds {
        let harness = harness(Model { kind, ..captured() });
        let main = harness.get_by_label(t(label)).rect();
        let switch = harness.get_by_label(t("ui.screenshot")).rect();
        assert!(main.right() <= switch.left(), "{label}: {main} {switch}");
    }
}

#[test]
fn the_kind_switch_asks_for_recording() {
    let mut harness = harness(model());
    click(&mut harness, t("record.title"));
    assert_eq!(
        harness.state().raised,
        vec![Action::SetKind(Kind::Recording)]
    );
}

#[test]
fn the_copy_button_says_that_it_copied() {
    let mut before = harness(captured());
    click(&mut before, t("ui.copy"));
    assert_eq!(before.state().raised, vec![Action::CopyToClipboard]);
    let after = harness(Model {
        copied: true,
        ..captured()
    });
    after.get_by_label(t("ui.copied"));
    assert!(after.query_by_label(t("ui.copy")).is_none());
}

#[test]
fn file_actions_wait_for_a_saved_file() {
    let mut harness = harness(captured());
    click(&mut harness, t("ui.save_more"));
    for key in ["cmd.copy_path", "cmd.open_folder", "cmd.open_with"] {
        assert!(harness.get_by_label(t(key)).accesskit_node().is_disabled());
    }
    harness.get_by_label(t("ui.after_saving"));
    click(&mut harness, t("cmd.save_as"));
    assert_eq!(harness.state().raised, vec![Action::SaveAs]);
}

#[test]
fn a_saved_file_can_be_opened_with_another_program() {
    let mut harness = harness(Model {
        saved_file: true,
        ..captured()
    });
    click(&mut harness, t("ui.save_more"));
    click(&mut harness, t("cmd.open_with"));
    assert_eq!(harness.state().raised, vec![Action::OpenWith]);
}

#[test]
fn the_card_that_stands_for_the_stored_mode_does_not_overwrite_it() {
    let mut harness = harness(Model {
        mode: ModeChoice::CurrentMonitor,
        monitor_count: Some(1),
        ..model()
    });
    click(&mut harness, t("mode.full_screen"));
    assert_eq!(harness.state().raised, vec![Action::TakeScreenshot]);
}

#[test]
fn the_more_menu_reaches_a_file_that_was_saved_without_an_editor() {
    let entries = [
        ("cmd.copy_path", Action::CopyPath),
        ("cmd.open_folder", Action::OpenFolder),
        ("cmd.open_with", Action::OpenWith),
    ];
    for (key, action) in entries {
        let mut harness = harness(Model {
            saved_file: true,
            ..model()
        });
        click(&mut harness, t("ui.more"));
        click(&mut harness, t(key));
        assert_eq!(harness.state().raised, vec![action]);
    }
}

#[test]
fn the_more_menu_has_no_file_actions_without_a_file() {
    let mut harness = harness(model());
    click(&mut harness, t("ui.more"));
    assert!(harness.query_by_label(t("cmd.copy_path")).is_none());
}

#[test]
fn the_more_menu_reaches_projects_and_quit() {
    let entries = [
        ("record.open_project", Action::Export(ExportAction::Browse)),
        ("record.open_export", Action::Export(ExportAction::Open)),
        ("cmd.quit", Action::Quit),
    ];
    for (key, action) in entries {
        let mut harness = harness(captured());
        click(&mut harness, t("ui.more"));
        click(&mut harness, t(key));
        assert_eq!(harness.state().raised, vec![action]);
    }
}

#[test]
fn the_options_popover_changes_the_capture_options() {
    let mut harness = harness(model());
    click(&mut harness, t("ui.options"));
    let switch = By::new()
        .role(egui::Role::Switch)
        .label(t("settings.include_pointer"));
    harness.get(switch).click();
    harness.run();
    let expected = Options {
        pointer: true,
        ..model().options
    };
    assert_eq!(harness.state().raised, vec![Action::SetOptions(expected)]);
}

#[test]
fn the_delay_popover_offers_the_capture_on_click() {
    let mut harness = harness(model());
    let name = format!("{}: {}", t("settings.delay"), t("ui.no_delay"));
    click(&mut harness, &name);
    let switch = By::new()
        .role(egui::Role::Switch)
        .label(t("capture.on_click"));
    harness.get(switch).click();
    harness.run();
    let expected = Options {
        on_click: true,
        ..model().options
    };
    assert_eq!(harness.state().raised, vec![Action::SetOptions(expected)]);
}

/// Every state of the window, to look for text that runs out of it.
pub fn scenes() -> Vec<(&'static str, Model<'static>)> {
    let recording = |state| {
        let mut model = model();
        model.recording.state = state;
        model
    };
    let kind = Kind::Recording;
    vec![
        ("launcher", model()),
        ("launcher-record", Model { kind, ..model() }),
        (
            "editor",
            Model {
                saved_file: true,
                ..captured()
            },
        ),
        ("editor-record", Model { kind, ..captured() }),
        (
            "countdown",
            Model {
                countdown: Some(3),
                ..model()
            },
        ),
        ("rec-countdown", recording(RecordingState::CountingDown)),
        ("starting", recording(RecordingState::Starting)),
        ("recording", recording(RecordingState::Recording)),
        ("paused", recording(RecordingState::Paused)),
        ("saving", recording(RecordingState::Saving)),
        ("exporting", recording(RecordingState::Exporting)),
    ]
}

fn assert_nothing_is_clipped(language: Language, scene: &str, model: Model<'static>, tool: Tool) {
    i18n::set_language(Language::En);
    let mut harness = harness(model);
    if let Some(editor) = harness.state_mut().editor.as_mut() {
        editor.set_tool(tool);
    }
    harness.set_size(egui::vec2(720.0, 480.0));
    // A machine without CJK fonts draws boxes of about the same width.
    let policy = egui::MissingGlyphPolicy::Tofu;
    harness.ctx.set_missing_glyph_policy(policy);
    fonts::apply(&harness.ctx, language.cjk());
    i18n::set_language(language);
    harness.run();
    let editor_scene = scene.starts_with("editor");
    let mut controls: Vec<(Option<String>, egui::Rect)> = Vec::new();
    for node in harness.query_all(By::new().predicate(|n| n.bounding_box().is_some())) {
        let (rect, name) = (node.rect(), node.accesskit_node().label());
        let inside = rect.left() >= -0.5 && rect.right() <= 720.5;
        let tall = !editor_scene || rect.top() >= -0.5 && rect.bottom() <= 480.5;
        assert!(
            inside && tall,
            "{language:?} {scene} {tool:?} {name:?} {rect:?}"
        );
        let role = node.accesskit_node().role();
        let control = [
            egui::Role::Button,
            egui::Role::RadioButton,
            egui::Role::Slider,
            egui::Role::Switch,
        ];
        if editor_scene && control.contains(&role) {
            controls.push((name, rect));
        }
    }
    assert_apart(&controls, &format!("{language:?} {scene} {tool:?}"));
}

fn assert_apart(controls: &[(Option<String>, egui::Rect)], scene: &str) {
    for (index, (name, rect)) in controls.iter().enumerate() {
        for (other, taken) in &controls[index + 1..] {
            let overlap = rect.shrink(0.5).intersects(taken.shrink(0.5));
            assert!(!overlap, "{scene} {name:?} {rect:?} on {other:?} {taken:?}");
        }
    }
}

/// The language is global, so this one runs in a process of its own.
#[test]
fn nothing_is_clipped_at_720_in_any_language() {
    const CHILD: &str = "FERROSHOT_ALL_LANGUAGES";
    if std::env::var_os(CHILD).is_none() {
        let name = "views::main_window::tests::nothing_is_clipped_at_720_in_any_language";
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture"])
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    for language in Language::ALL {
        for (scene, model) in scenes() {
            assert_nothing_is_clipped(language, scene, model, Tool::Select);
        }
        for tool in Tool::ALL {
            assert_nothing_is_clipped(language, "editor-tool", captured(), tool);
        }
    }
}

#[test]
fn saving_and_exporting_name_the_file() {
    for state in [RecordingState::Saving, RecordingState::Exporting] {
        let mut model = model();
        model.recording.state = state;
        let harness = harness(model);
        harness.get_by_label("/home/me/Videos/Recording_20260718_101500.mp4");
    }
}
