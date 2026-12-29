// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The two layouts of the export window, its running state and every language.

use super::*;
use egui::vec2;
use egui_kittest::kittest::By;
use ferroshot_app::i18n::{self, Language, tr};

fn sized(size: egui::Vec2, progress: Option<f32>) -> Harness<'static, State> {
    let mut harness = harness(progress);
    harness.set_size(size);
    harness.run_steps(3);
    harness
}

#[test]
fn the_controls_sit_beside_the_preview_or_below_it() {
    for (size, beside) in [(WINDOW_SIZE, true), (MIN_WINDOW_SIZE, false)] {
        let harness = sized(size.into(), None);
        let name = harness.get_by_label("a.mp4").rect();
        let first = harness
            .get_by_role_and_label(Role::Label, t("record.settings.highlight"))
            .rect();
        assert_eq!(first.left() > size[0] / 2.0, beside, "{size:?} {first:?}");
        assert_eq!(first.top() > name.bottom() + 100.0, !beside, "{first:?}");
    }
}

#[test]
fn a_running_export_shows_how_far_it_is_and_locks_the_effects() {
    let harness = sized(WINDOW_SIZE.into(), Some(0.64));
    harness.get_by_label(&tr("record.exporting", &[("n", "64")]));
    let highlight = t("record.settings.highlight");
    let switch = harness.get_by_role_and_label(Role::Switch, highlight);
    assert!(switch.accesskit_node().is_disabled());
    let delete = t("record.export.delete_project");
    assert!(
        harness
            .query_by_role_and_label(Role::Switch, delete)
            .is_none()
    );
    let close = harness.get_by_label(t("button.close"));
    assert!(!close.accesskit_node().is_disabled());
}

fn assert_fits(harness: &Harness<'static, State>, width: f32, scene: &str) {
    for node in harness.query_all(By::new().predicate(|n| n.bounding_box().is_some())) {
        let (rect, name) = (node.rect(), node.accesskit_node().label());
        let skip = matches!(
            node.accesskit_node().role(),
            Role::Window | Role::GenericContainer
        );
        let inside = rect.left() >= -0.5 && rect.right() <= width + 0.5;
        assert!(skip || inside, "{scene} {name:?} {rect:?}");
    }
}

/// The language is global, so this one runs in a process of its own.
#[test]
fn nothing_is_clipped_in_any_language() {
    const CHILD: &str = "FERROSHOT_EXPORT_LANGUAGES";
    if std::env::var_os(CHILD).is_none() {
        let name = "views::export::tests::window::nothing_is_clipped_in_any_language";
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture"])
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    for language in Language::ALL {
        for size in [MIN_WINDOW_SIZE, [BESIDE_WIDTH, 480.0], WINDOW_SIZE] {
            for progress in [None, Some(0.5)] {
                i18n::set_language(Language::En);
                let mut harness = harness(progress);
                harness.set_size(vec2(size[0], size[1]));
                let policy = egui::MissingGlyphPolicy::Tofu;
                harness.ctx.set_missing_glyph_policy(policy);
                crate::fonts::apply(&harness.ctx, language.cjk());
                i18n::set_language(language);
                harness.run_steps(4);
                assert_fits(&harness, size[0], &format!("{language:?} {size:?}"));
            }
        }
    }
}
