// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use ferroshot_app::editor::Tool;
use ferroshot_app::i18n::t;
use ferroshot_core::capture::CaptureMode;
use ferroshot_core::geometry::Rect;

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn captured(clipboard: Box<dyn ClipboardSink>) -> Rig {
    let mut rig = rig_with(clipboard, AfterCapture::OpenEditor, false);
    rig.act(Action::TakeScreenshot);
    rig.run_until_idle();
    frame(&mut rig, Vec::new());
    rig
}

fn escape(rig: &mut Rig) {
    frame(rig, vec![key(egui::Key::Escape)]);
    frame(rig, Vec::new());
}

fn editor(rig: &mut Rig) -> &mut ferroshot_app::editor::Editor {
    rig.app.flow.editor_mut().expect("the capture is open")
}

fn draw_rect(rig: &mut Rig) {
    let at = |x, y| ferroshot_core::annotate::Point2 { x, y };
    let editor = editor(rig);
    editor.set_tool(Tool::Rect);
    editor.begin_drag(at(10.0, 10.0));
    editor.update_drag(at(60.0, 60.0));
    editor.commit_drag();
}

#[test]
fn escape_steps_back_and_keeps_an_annotated_capture() {
    let mut rig = captured(Box::new(Nothing));
    draw_rect(&mut rig);
    editor(&mut rig).set_pending_crop(Rect::new(0, 0, 20, 20));
    escape(&mut rig);
    assert!(editor(&mut rig).pending_crop().is_none());
    assert_eq!(editor(&mut rig).selection(), Some(0));
    escape(&mut rig);
    assert_eq!(editor(&mut rig).selection(), None);
    assert_eq!(editor(&mut rig).tool(), Tool::Rect);
    escape(&mut rig);
    assert_eq!(editor(&mut rig).tool(), Tool::Select);
    escape(&mut rig);
    assert_eq!(editor(&mut rig).document().shapes.len(), 1);
}

#[test]
fn escape_closes_a_capture_without_changes() {
    let mut rig = captured(Box::new(Nothing));
    escape(&mut rig);
    assert!(rig.app.flow.editor().is_none());
}

#[test]
fn escape_in_the_text_entry_only_discards_the_text() {
    let mut rig = captured(Box::new(Nothing));
    rig.act(Action::SelectTool(Tool::Text));
    let canvas = egui::pos2(500.0, 320.0);
    for events in [
        vec![egui::Event::PointerMoved(canvas)],
        vec![click(canvas, true)],
        vec![click(canvas, false)],
        Vec::new(),
        Vec::new(),
    ] {
        frame(&mut rig, events);
    }
    assert!(rig.ctx.text_edit_focused());
    escape(&mut rig);
    assert!(!rig.ctx.text_edit_focused());
    assert_eq!(editor(&mut rig).tool(), Tool::Text);
}

#[test]
fn a_focused_button_does_not_block_the_window_shortcuts() {
    let copied = CopiedImages::default();
    let mut rig = captured(Box::new(copied.clone()));
    frame(&mut rig, vec![key(egui::Key::Tab)]);
    frame(&mut rig, Vec::new());
    assert!(rig.ctx.memory(|m| m.focused()).is_some());
    frame(&mut rig, vec![egui::Event::Copy]);
    assert_eq!(copied.0.load(Ordering::Relaxed), 1);
    frame(&mut rig, vec![key(egui::Key::P)]);
    assert_eq!(editor(&mut rig).tool(), Tool::Pen);
}

/// The names of everything the main window shows.
fn labels(rig: &mut Rig) -> Vec<String> {
    rig.ctx.enable_accesskit();
    let Rig {
        ctx, app, frame, ..
    } = rig;
    let mut output = ctx.run_ui(Default::default(), |ui| eframe::App::ui(app, ui, frame));
    output.textures_delta.clear();
    let update = output.platform_output.accesskit_update.expect("accesskit");
    let names = update.nodes.iter();
    names
        .filter_map(|(_, node)| node.label().or(node.value()).map(str::to_owned))
        .collect()
}

#[test]
fn the_countdown_names_the_mode_of_the_pending_capture() {
    let mut rig = rig(AfterCapture::OpenEditor, false);
    let mut settings = rig.app.flow.settings().clone();
    settings.delay_ms = 30_000;
    rig.app.flow.update_settings(settings);
    rig.act(Action::Capture(CaptureMode::ActiveWindow));
    let shown = labels(&mut rig);
    assert!(
        shown.iter().any(|l| l == t("mode.active_window")),
        "{shown:?}"
    );
}

#[test]
fn a_minimised_window_is_not_on_screen() {
    let rig = rig(AfterCapture::OpenEditor, false);
    assert!(rig.app.is_on_screen(&rig.ctx));
    let mut input = egui::RawInput::default();
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .minimized = Some(true);
    let mut output = rig.ctx.run_ui(input, |_| {});
    output.textures_delta.clear();
    assert!(!rig.app.is_on_screen(&rig.ctx));
}
