// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Esc, the narrow window and every language.

use super::*;
use egui::accesskit::Role;
use egui::{Key, Rect, vec2};
use egui_kittest::kittest::By;
use egui_theme::settings::{MIN_WINDOW_SIZE, WINDOW_SIZE};
use egui_theme::widgets::CONTENT_PADDING;

#[test]
fn esc_empties_the_search_first_and_then_closes() {
    let mut harness = harness();
    search(&mut harness, "pointer");
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().0.navigation.is_searching());
    assert!(harness.state().1.is_empty());
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().1, vec![Action::CloseSettings]);
}

#[test]
fn a_narrow_window_puts_the_control_below_its_name() {
    for (width, below) in [(MIN_WINDOW_SIZE[0], true), (WINDOW_SIZE[0], false)] {
        let mut harness = harness();
        harness.state_mut().0.navigation.open(Tab::Save);
        harness.set_size(vec2(width, 640.0));
        harness.run();
        let name = harness
            .get_by_role_and_label(Role::Label, t("settings.quality"))
            .rect();
        let list = harness.get_by_role(Role::Slider).rect();
        assert_eq!(
            list.top() >= name.bottom(),
            below,
            "{width} {name:?} {list:?}"
        );
    }
}

const CONTROLS: [Role; 6] = [
    Role::Button,
    Role::RadioButton,
    Role::Slider,
    Role::Switch,
    Role::TextInput,
    Role::ComboBox,
];

/// Nothing may leave the window sideways, and no two controls may share space.
fn assert_fits(harness: &Harness<'static, State>, scene: &str) {
    let right = MIN_WINDOW_SIZE[0] - f32::from(CONTENT_PADDING) + 0.5;
    let mut controls: Vec<(Option<String>, Rect)> = Vec::new();
    for node in harness.query_all(By::new().predicate(|n| n.bounding_box().is_some())) {
        let (rect, name) = (node.rect(), node.accesskit_node().label());
        let window = node.accesskit_node().role() == Role::Window;
        let inside = rect.left() >= -0.5 && (window || rect.right() <= right);
        let whole = node.accesskit_node().role() == Role::GenericContainer;
        assert!(inside || whole, "{scene} {name:?} {rect:?}");
        if CONTROLS.contains(&node.accesskit_node().role()) {
            controls.push((name, rect));
        }
    }
    assert_apart(&controls, scene);
}

fn assert_apart(controls: &[(Option<String>, Rect)], scene: &str) {
    for (index, (name, rect)) in controls.iter().enumerate() {
        for (other, taken) in &controls[index + 1..] {
            let overlap = rect.shrink(0.5).intersects(taken.shrink(0.5));
            assert!(!overlap, "{scene} {name:?} {rect:?} on {other:?} {taken:?}");
        }
    }
}

/// The language is global, so this one runs in a process of its own.
#[test]
fn nothing_is_clipped_in_the_smallest_window_in_any_language() {
    const CHILD: &str = "FERROSHOT_SETTINGS_LANGUAGES";
    if std::env::var_os(CHILD).is_none() {
        let name = "views::settings::tests::window::\
                    nothing_is_clipped_in_the_smallest_window_in_any_language";
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture"])
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    for language in Language::ALL {
        for tab in Tab::ALL {
            i18n::set_language(Language::En);
            let mut harness = harness();
            harness.state_mut().0.navigation.open(tab);
            harness
                .state_mut()
                .0
                .set_recording_info(known(InputAccess::NeedsPermission));
            harness.set_size(vec2(MIN_WINDOW_SIZE[0], 3000.0));
            let policy = egui::MissingGlyphPolicy::Tofu;
            harness.ctx.set_missing_glyph_policy(policy);
            crate::fonts::apply(&harness.ctx, language.cjk());
            i18n::set_language(language);
            harness.run_steps(4);
            assert_fits(&harness, &format!("{language:?} {tab:?}"));
        }
    }
}
