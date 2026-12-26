use super::*;
use crate::command::Keymap;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable};
use ferroshot_app::editor::Tool;
use ferroshot_app::i18n::t;
use ferroshot_core::annotate::Shape;
use ferroshot_core::geometry::Rect as PixelRect;
use image::{Rgba, RgbaImage};

struct Fixture {
    editor: Editor,
    state: EditorViewState,
    actions: Vec<Action>,
    keymap: Keymap,
}

fn harness() -> Harness<'static, Fixture> {
    let fixture = Fixture {
        editor: Editor::new(RgbaImage::from_pixel(200, 100, Rgba([20, 40, 60, 255]))),
        state: EditorViewState::new(),
        actions: Vec::new(),
        keymap: Keymap::resolve(&Default::default()),
    };
    let mut harness = Harness::builder()
        .with_size(vec2(900.0, 600.0))
        .build_ui_state(
            |ui, f: &mut Fixture| {
                ui.horizontal(|ui| zoom::show(ui, &mut f.state));
                let raised = show(ui, &mut f.editor, &mut f.state, &f.keymap);
                f.actions.extend(raised);
            },
            fixture,
        );
    harness.run_steps(3);
    harness
}

fn button(harness: &mut Harness<'_, Fixture>, pos: Pos2, pressed: bool) {
    harness.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(3);
}

fn drag(harness: &mut Harness<'_, Fixture>, from: Pos2, to: Pos2) {
    harness.hover_at(from);
    harness.run_steps(3);
    button(harness, from, true);
    harness.hover_at(to);
    harness.run_steps(3);
    button(harness, to, false);
}

fn on_image(harness: &Harness<'_, Fixture>, x: f32, y: f32) -> Pos2 {
    harness.state().state.screen_of(x, y)
}

fn use_tool(harness: &mut Harness<'_, Fixture>, tool: Tool) {
    let button = By::new()
        .role(egui::Role::Button)
        .label(t(tool.label_key()));
    harness.get(button).click();
    harness.run_steps(3);
}

fn shapes(harness: &Harness<'_, Fixture>) -> Vec<Shape> {
    harness.state().editor.document().shapes.clone()
}

#[test]
fn dragging_with_the_rectangle_tool_adds_a_rect_at_image_coordinates() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Rect);
    let (from, to) = (
        on_image(&harness, 20.0, 10.0),
        on_image(&harness, 120.0, 60.0),
    );
    drag(&mut harness, from, to);
    let all = shapes(&harness);
    let [Shape::Rect { rect, .. }] = all.as_slice() else {
        panic!("expected one rect, got {:?}", shapes(&harness));
    };
    assert_eq!(*rect, PixelRect::new(20, 10, 100, 50));
}

#[test]
fn the_pen_records_the_whole_stroke() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Pen);
    harness.hover_at(on_image(&harness, 10.0, 10.0));
    harness.run_steps(3);
    let start = on_image(&harness, 10.0, 10.0);
    button(&mut harness, start, true);
    for (x, y) in [(30.0, 20.0), (50.0, 15.0), (70.0, 40.0)] {
        harness.hover_at(on_image(&harness, x, y));
        harness.run_steps(3);
    }
    assert!(harness.state().editor.preview().is_some());
    let end = on_image(&harness, 70.0, 40.0);
    button(&mut harness, end, false);
    let all = shapes(&harness);
    let [Shape::Pen { points, .. }] = all.as_slice() else {
        panic!("expected one pen stroke");
    };
    assert!(points.len() >= 4);
}

#[test]
fn clicking_with_the_marker_tool_places_numbered_markers() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Marker);
    for x in [30.0, 90.0] {
        let at = on_image(&harness, x, 50.0);
        harness.hover_at(at);
        harness.run_steps(3);
        button(&mut harness, at, true);
        button(&mut harness, at, false);
    }
    let numbers: Vec<u32> = shapes(&harness)
        .iter()
        .filter_map(|s| match s {
            Shape::Marker { n, .. } => Some(*n),
            _ => None,
        })
        .collect();
    assert_eq!(numbers, vec![1, 2]);
}

#[test]
fn selecting_and_dragging_moves_a_shape_in_one_undo_step() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Rect);
    let (from, to) = (
        on_image(&harness, 20.0, 20.0),
        on_image(&harness, 80.0, 60.0),
    );
    drag(&mut harness, from, to);
    use_tool(&mut harness, Tool::Select);
    let (grab, drop) = (
        on_image(&harness, 20.0, 40.0),
        on_image(&harness, 50.0, 50.0),
    );
    drag(&mut harness, grab, drop);
    let all = shapes(&harness);
    let [Shape::Rect { rect, .. }] = all.as_slice() else {
        panic!("expected one rect");
    };
    assert_eq!((rect.x, rect.y), (50, 30));
    assert!(harness.state_mut().editor.undo());
    let all = shapes(&harness);
    let [Shape::Rect { rect, .. }] = all.as_slice() else {
        panic!("expected one rect");
    };
    assert_eq!((rect.x, rect.y), (20, 20));
}

#[test]
fn a_click_on_a_shape_selects_it_without_adding_an_undo_step() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Rect);
    let (from, to) = (
        on_image(&harness, 20.0, 20.0),
        on_image(&harness, 80.0, 60.0),
    );
    drag(&mut harness, from, to);
    use_tool(&mut harness, Tool::Select);
    let edge = on_image(&harness, 20.0, 40.0);
    harness.hover_at(edge);
    harness.run_steps(3);
    button(&mut harness, edge, true);
    button(&mut harness, edge, false);
    assert_eq!(harness.state().editor.selection(), Some(0));
    assert!(harness.state_mut().editor.undo());
    assert!(shapes(&harness).is_empty());
}

#[test]
fn the_text_tool_opens_an_entry_that_commits_on_enter() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Text);
    let at = on_image(&harness, 40.0, 30.0);
    harness.hover_at(at);
    harness.run_steps(3);
    button(&mut harness, at, true);
    button(&mut harness, at, false);
    harness.run_steps(3);
    assert!(harness.state().state.text.is_some());
    harness
        .state_mut()
        .state
        .text
        .as_mut()
        .unwrap()
        .type_text("hello");
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    assert!(harness.state().state.text.is_none());
    let all = shapes(&harness);
    let [Shape::Text { text, pos, .. }] = all.as_slice() else {
        panic!("expected one text");
    };
    assert_eq!(text, "hello");
    assert_eq!((pos.x.round(), pos.y.round()), (40.0, 30.0));
}

#[test]
fn escape_discards_the_text_entry() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Text);
    let at = on_image(&harness, 40.0, 30.0);
    harness.hover_at(at);
    harness.run_steps(3);
    button(&mut harness, at, true);
    button(&mut harness, at, false);
    harness.run_steps(3);
    harness
        .state_mut()
        .state
        .text
        .as_mut()
        .unwrap()
        .type_text("nope");
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert!(harness.state().state.text.is_none());
    assert!(shapes(&harness).is_empty());
}

#[test]
fn a_crop_is_dragged_adjusted_by_its_handles_and_applied_with_the_button() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Crop);
    let (from, to) = (
        on_image(&harness, 20.0, 20.0),
        on_image(&harness, 120.0, 70.0),
    );
    drag(&mut harness, from, to);
    assert_eq!(
        harness.state().editor.pending_crop(),
        Some(PixelRect::new(20, 20, 100, 50))
    );
    let corner = on_image(&harness, 120.0, 70.0);
    let moved = on_image(&harness, 160.0, 90.0);
    drag(&mut harness, corner, moved);
    assert_eq!(
        harness.state().editor.pending_crop(),
        Some(PixelRect::new(20, 20, 140, 70))
    );
    harness.get_by_label(t("editor.apply_crop")).click();
    harness.run_steps(3);
    assert_eq!(harness.state().editor.base().dimensions(), (140, 70));
    assert!(harness.state().editor.is_cropped());
}

#[test]
fn escape_drops_the_pending_crop() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Crop);
    let (from, to) = (
        on_image(&harness, 20.0, 20.0),
        on_image(&harness, 120.0, 70.0),
    );
    drag(&mut harness, from, to);
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert_eq!(harness.state().editor.pending_crop(), None);
}

#[test]
fn the_texture_is_uploaded_again_only_after_the_document_changes() {
    let mut harness = harness();
    let id = |h: &Harness<'_, Fixture>| h.state().state.first_texture_id();
    let before = id(&harness);
    harness.run_steps(3);
    assert_eq!(id(&harness), before);
    use_tool(&mut harness, Tool::Rect);
    let (from, to) = (
        on_image(&harness, 20.0, 20.0),
        on_image(&harness, 80.0, 60.0),
    );
    drag(&mut harness, from, to);
    assert_ne!(id(&harness), before);
}

#[test]
fn ctrl_wheel_zooms_and_fit_restores_the_view() {
    let mut harness = harness();
    let fit = harness.state().state.view.zoom();
    harness.hover_at(on_image(&harness, 100.0, 50.0));
    harness.run_steps(3);
    harness.event(Event::Zoom(1.5));
    harness.run_steps(3);
    assert!(harness.state().state.view.zoom() > fit);
    harness.get_by_label(t("editor.zoom_fit")).click();
    harness.run_steps(3);
    assert!(harness.state().state.view.is_fit());
}

#[test]
fn the_history_buttons_raise_actions_only_when_there_is_something_to_undo() {
    let mut harness = harness();
    assert!(harness.query_by_label(t("cmd.undo")).is_some());
    use_tool(&mut harness, Tool::Rect);
    let (from, to) = (
        on_image(&harness, 20.0, 20.0),
        on_image(&harness, 80.0, 60.0),
    );
    drag(&mut harness, from, to);
    harness.get_by_label(t("cmd.undo")).click();
    harness.run_steps(3);
    assert_eq!(harness.state().actions, vec![Action::Undo]);
}

fn canvas(harness: &Harness<'_, Fixture>) -> (Pos2, egui::Vec2) {
    let state = &harness.state().state;
    (state.projection.origin, state.canvas_size())
}

#[test]
fn every_tool_shows_its_properties_and_leaves_the_canvas_where_it_is() {
    let mut harness = harness();
    let before = canvas(&harness);
    for tool in Tool::ALL {
        use_tool(&mut harness, tool);
        assert_eq!(canvas(&harness), before, "{tool:?}");
        let wanted = style_controls::options_for(tool);
        let red = harness.query_by_label(t("color.red")).is_some();
        assert_eq!(red, wanted.color, "{tool:?}");
        let switch = By::new().role(egui::Role::Switch).label(t("editor.fill"));
        let fill = harness.query(switch).is_some();
        assert_eq!(fill, wanted.fill, "{tool:?}");
        if let Some(hint) = wanted.hint {
            harness.get_by_label(t(hint));
        }
    }
}

#[test]
fn the_colours_the_slider_and_the_switch_change_the_style() {
    let mut harness = harness();
    use_tool(&mut harness, Tool::Rect);
    harness.get_by_label(t("color.blue")).click();
    harness.run_steps(3);
    assert_eq!(harness.state().editor.style().color, [0, 144, 255, 255]);
    let switch = By::new().role(egui::Role::Switch).label(t("editor.fill"));
    harness.get(switch).click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().editor.style().fill,
        Some([0, 144, 255, 255])
    );
    harness.get_by_label(t("color.black")).click();
    harness.run_steps(3);
    assert_eq!(harness.state().editor.style().fill, Some([17, 17, 17, 255]));
    let slider = By::new().role(egui::Role::Slider).label(t("editor.width"));
    harness.get(slider).focus();
    harness.run_steps(3);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(3);
    assert!((harness.state().editor.style().width - 5.0).abs() < f32::EPSILON);
}

#[test]
fn undo_and_redo_are_enabled_only_with_something_to_take_back() {
    let disabled =
        |h: &Harness<'_, Fixture>, key| h.get_by_label(t(key)).accesskit_node().is_disabled();
    let mut harness = harness();
    assert!(disabled(&harness, "cmd.undo") && disabled(&harness, "cmd.redo"));
    use_tool(&mut harness, Tool::Rect);
    let (from, to) = (
        on_image(&harness, 20.0, 20.0),
        on_image(&harness, 80.0, 60.0),
    );
    drag(&mut harness, from, to);
    assert!(!disabled(&harness, "cmd.undo") && disabled(&harness, "cmd.redo"));
    assert!(harness.state_mut().editor.undo());
    harness.run_steps(3);
    assert!(disabled(&harness, "cmd.undo") && !disabled(&harness, "cmd.redo"));
}
