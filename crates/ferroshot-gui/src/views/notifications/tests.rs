use super::*;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn notice(level: Level, folder: Option<&str>) -> Notice {
    Notice {
        level,
        text: "Saved to shot.png".into(),
        folder: folder.map(PathBuf::from),
    }
}

#[test]
fn errors_stay_longer_than_information() {
    let mut toasts = Toasts::default();
    toasts.push(notice(Level::Info, None), 0.0);
    toasts.push(notice(Level::Error, None), 0.0);
    toasts.prune(INFO_SECS + 0.1);
    assert_eq!(toasts.items.len(), 1);
    assert_eq!(toasts.items[0].notice.level, Level::Error);
    toasts.prune(ERROR_SECS + 0.1);
    assert!(toasts.items.is_empty());
}

#[test]
fn the_folder_button_hands_back_the_folder_and_removes_the_toast() {
    let mut toasts = Toasts::default();
    toasts.push(notice(Level::Info, Some("/pictures")), 0.0);
    let mut opened = None;
    let mut harness = Harness::builder().build_ui(|ui| {
        opened = opened.take().or(toasts.show(ui.ctx(), 0.0));
    });
    harness.run();
    harness.get_by_label(t("cmd.open_folder")).click();
    harness.run();
    drop(harness);
    assert_eq!(opened, Some(PathBuf::from("/pictures")));
    assert!(toasts.items.is_empty());
}

#[test]
fn the_text_is_shown_while_the_toast_lives() {
    let mut toasts = Toasts::default();
    toasts.push(notice(Level::Error, None), 0.0);
    let harness = Harness::builder().build_ui(|ui| {
        toasts.show(ui.ctx(), 0.0);
    });
    assert!(harness.query_by_label("Saved to shot.png").is_some());
    assert!(harness.query_by_label(t("cmd.open_folder")).is_none());
}

#[test]
fn a_toast_can_be_dismissed() {
    let mut toasts = Toasts::default();
    toasts.push(notice(Level::Error, Some("/pictures")), 0.0);
    let mut opened = None;
    let mut harness = Harness::builder().build_ui(|ui| {
        opened = opened.take().or(toasts.show(ui.ctx(), 0.0));
    });
    harness.run();
    harness.get_by_label(t("ui.dismiss")).click();
    harness.run();
    drop(harness);
    assert_eq!(opened, None);
    assert!(toasts.items.is_empty());
}
