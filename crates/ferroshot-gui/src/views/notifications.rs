//! Messages about what just happened, shown over the window. One that names a folder offers to open it.

use super::CONTENT_PADDING;
use super::widgets::Button;
use crate::icons::{self, Icon};
use crate::theme::{self, CONTROL_HEIGHT, GAP};
use egui::{Align2, Area, Context, Frame, Id, Label, Margin, Order, Response, Sense, Ui, vec2};
use ferroshot_app::i18n::t;
use ferroshot_app::workflow::{Level, Notice};
use std::path::PathBuf;

const INFO_SECS: f64 = 4.0;
const ERROR_SECS: f64 = 8.0;
const MAX_WIDTH: f32 = 420.0;
const ICON_PT: f32 = 20.0;

struct Toast {
    notice: Notice,
    until: f64,
}

#[derive(Default)]
pub struct Toasts {
    items: Vec<Toast>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    Dismiss,
    OpenFolder,
}

impl Toasts {
    pub fn push(&mut self, notice: Notice, now: f64) {
        let lifetime = match notice.level {
            Level::Info => INFO_SECS,
            Level::Error => ERROR_SECS,
        };
        self.items.push(Toast {
            notice,
            until: now + lifetime,
        });
    }

    fn prune(&mut self, now: f64) {
        self.items.retain(|toast| toast.until > now);
    }

    /// Draws the toasts in the lower right corner, `lift` above the bottom edge. Returns the folder
    /// the user asked to open.
    pub fn show(&mut self, ctx: &Context, lift: f32) -> Option<PathBuf> {
        let now = ctx.input(|input| input.time);
        self.prune(now);
        let next_expiry = self.items.iter().map(|toast| toast.until).reduce(f64::min);
        let next_expiry = next_expiry?;
        ctx.request_repaint_after_secs((next_expiry - now).max(0.0) as f32);
        let margin = f32::from(CONTENT_PADDING);
        let width = MAX_WIDTH.min(ctx.content_rect().width() - 2.0 * margin);
        let mut chosen = None;
        Area::new(Id::unique("toasts"))
            .order(Order::Tooltip)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-margin, -margin - lift))
            .show(ctx, |ui| {
                chosen = self
                    .items
                    .iter()
                    .enumerate()
                    .filter_map(|(index, toast)| Some((index, show_one(ui, toast, width)?)))
                    .last();
            });
        let (index, choice) = chosen?;
        let toast = self.items.remove(index);
        toast.notice.folder.filter(|_| choice == Choice::OpenFolder)
    }
}

fn show_one(ui: &mut Ui, toast: &Toast, width: f32) -> Option<Choice> {
    let frame = Frame::popup(ui.style()).inner_margin(Margin::same(CONTENT_PADDING));
    let text_width =
        width - 2.0 * f32::from(CONTENT_PADDING) - ICON_PT - CONTROL_HEIGHT - 2.0 * GAP;
    frame
        .show(ui, |ui| {
            let dismiss = ui
                .horizontal(|ui| {
                    level_icon(ui, toast.notice.level);
                    ui.vertical(|ui| {
                        ui.set_max_width(text_width);
                        ui.add(Label::new(&toast.notice.text).wrap());
                    });
                    ui.add(Button::icon_only(Icon::Cancel, t("ui.dismiss")))
                })
                .inner;
            chosen(ui, toast, dismiss)
        })
        .inner
}

fn chosen(ui: &mut Ui, toast: &Toast, dismiss: Response) -> Option<Choice> {
    if dismiss.clicked() {
        return Some(Choice::Dismiss);
    }
    toast.notice.folder.as_ref()?;
    let open = Button::new(t("cmd.open_folder")).icon(Icon::OpenFolder);
    let clicked = ui
        .horizontal(|ui| {
            ui.add_space(ICON_PT + GAP);
            ui.add(open).clicked()
        })
        .inner;
    clicked.then_some(Choice::OpenFolder)
}

fn level_icon(ui: &mut Ui, level: Level) {
    let colors = theme::colors(ui.ctx());
    let (icon, colour) = match level {
        Level::Info => (Icon::Success, colors.accent_text),
        Level::Error => (Icon::Error, colors.error_text),
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ICON_PT, ICON_PT), Sense::hover());
    icons::image(ui.ctx(), icon, ICON_PT)
        .tint(colour)
        .paint_at(ui, rect);
}

#[cfg(test)]
mod tests;
