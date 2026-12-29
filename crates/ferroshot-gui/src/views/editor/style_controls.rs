// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! The style and crop controls of the current tool.

use crate::icons::Icon;
use crate::views::widgets::{Button, Kind, ValueSlider, popover, swatch, toggle};
use egui::{Color32, RichText, Ui, color_picker};
use ferroshot_app::editor::{Editor, Tool};
use ferroshot_app::i18n::t;

/// The offered colours. The optional ones give way in a narrow window.
const SWATCHES: [(&str, [u8; 3], bool); 8] = [
    ("color.red", [0xE5, 0x48, 0x4D], false),
    ("color.orange", [0xF7, 0x6B, 0x15], true),
    ("color.yellow", [0xFF, 0xD6, 0x0A], false),
    ("color.green", [0x30, 0xA4, 0x6C], true),
    ("color.blue", [0x00, 0x90, 0xFF], false),
    ("color.purple", [0x8E, 0x4E, 0xC6], true),
    ("color.black", [0x11, 0x11, 0x11], false),
    ("color.white", [0xFF, 0xFF, 0xFF], false),
];
const SWATCH_SPACING: f32 = 4.0;
const SLIDER_WIDTH: f32 = 140.0;
const NARROW_SLIDER_WIDTH: f32 = 72.0;

/// Which style controls matter for a tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub color: bool,
    pub width: bool,
    pub fill: bool,
    pub text_size: bool,
    pub crop: bool,
    pub hint: Option<&'static str>,
}

pub fn options_for(tool: Tool) -> Options {
    let none = Options::default();
    let hinted = |hint| Options {
        hint: Some(hint),
        ..none
    };
    let stroked = Options {
        color: true,
        width: true,
        ..none
    };
    match tool {
        Tool::Select => hinted("hint.select"),
        Tool::Blur => hinted("hint.blur"),
        Tool::Pixelate => hinted("hint.pixelate"),
        Tool::Pen | Tool::Highlighter | Tool::Line | Tool::Arrow => stroked,
        Tool::Rect | Tool::Ellipse => Options {
            fill: true,
            ..stroked
        },
        Tool::Text => Options {
            color: true,
            text_size: true,
            ..none
        },
        Tool::Marker => Options {
            color: true,
            ..none
        },
        Tool::Crop => Options { crop: true, ..none },
    }
}

/// `level` is how far the row has had to shrink, see the properties strip.
pub fn show(ui: &mut Ui, editor: &mut Editor, wanted: Options, level: usize) {
    if let Some(hint) = wanted.hint {
        ui.label(RichText::new(t(hint)).weak());
    }
    if wanted.color {
        colors(ui, editor, level < 3);
    }
    let width = if level < 4 {
        SLIDER_WIDTH
    } else {
        NARROW_SLIDER_WIDTH
    };
    let named = level < 2;
    if wanted.width {
        let value = &mut editor.style_mut().width;
        labelled_slider(ui, value, 1.0..=24.0, width, "editor.width", named);
    }
    if wanted.text_size {
        let value = &mut editor.style_mut().text_size;
        labelled_slider(ui, value, 8.0..=96.0, width, "editor.text_size", named);
    }
    if wanted.fill {
        fill(ui, editor);
    }
    if wanted.crop || editor.pending_crop().is_some() || editor.is_cropped() {
        crop(ui, editor, wanted.crop, level);
    }
}

fn labelled_slider(
    ui: &mut Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    key: &'static str,
    named: bool,
) {
    if named {
        ui.label(t(key));
    }
    ui.add(
        ValueSlider::new(value, range, t(key))
            .width(width)
            .compact(),
    );
}

fn set_color(editor: &mut Editor, color: [u8; 4]) {
    let style = editor.style_mut();
    style.color = color;
    style.fill = style.fill.map(|_| color);
}

fn colors(ui: &mut Ui, editor: &mut Editor, all: bool) {
    let current = editor.style().color;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = SWATCH_SPACING;
        for (key, [r, g, b], optional) in SWATCHES {
            if optional && !all {
                continue;
            }
            let color = Color32::from_rgb(r, g, b);
            let selected = current == color.to_array();
            if swatch(ui, Some(color), t(key), selected).clicked() {
                set_color(editor, color.to_array());
            }
        }
        custom_color(ui, editor);
    });
}

fn custom_color(ui: &mut Ui, editor: &mut Editor) {
    let [r, g, b, a] = editor.style().color;
    let custom = !SWATCHES.iter().any(|(_, rgb, _)| *rgb == [r, g, b]);
    let mut picked = Color32::from_rgba_unmultiplied(r, g, b, a);
    let shown = custom.then_some(picked);
    let trigger = swatch(ui, shown, t("editor.custom_color"), custom);
    popover(&trigger, |ui| {
        if color_picker::color_picker_color32(ui, &mut picked, color_picker::Alpha::Opaque) {
            set_color(editor, picked.to_srgba_unmultiplied());
        }
    });
}

fn fill(ui: &mut Ui, editor: &mut Editor) {
    let style = editor.style_mut();
    let mut on = style.fill.is_some();
    ui.label(t("editor.fill"));
    if toggle(ui, &mut on, t("editor.fill")).changed() {
        style.fill = on.then_some(style.color);
    }
}

/// With another tool only the icons stay, to get back to the crop that is pending or applied.
fn crop(ui: &mut Ui, editor: &mut Editor, named: bool, level: usize) {
    let pending = editor.pending_crop().is_some();
    let apply = crop_button(
        ui,
        pending,
        Icon::APPLY,
        "editor.apply_crop",
        named && level < 3,
    );
    let discard = crop_button(
        ui,
        pending,
        Icon::CANCEL,
        "editor.cancel_crop",
        named && level < 2,
    );
    let cropped = editor.is_cropped();
    let revert = crop_button(
        ui,
        cropped,
        Icon::REVERT,
        "editor.revert_crop",
        named && level < 2,
    );
    if apply {
        editor.apply_crop();
    }
    if discard {
        editor.cancel_crop();
    }
    if revert {
        editor.revert_crop();
    }
}

fn crop_button(ui: &mut Ui, enabled: bool, icon: Icon, key: &'static str, named: bool) -> bool {
    let name = t(key);
    let kind = if icon == Icon::APPLY {
        Kind::Primary
    } else {
        Kind::Normal
    };
    let button = Button::new(name)
        .text(named.then_some(name))
        .icon(icon)
        .kind(kind);
    let button = if named { button } else { button.hint(name) };
    ui.add_enabled(enabled, button).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawing_tools_offer_color_and_width_and_only_shapes_offer_fill() {
        for tool in [
            Tool::Pen,
            Tool::Highlighter,
            Tool::Line,
            Tool::Arrow,
            Tool::Rect,
            Tool::Ellipse,
        ] {
            let options = options_for(tool);
            assert!(options.color && options.width, "{tool:?}");
            assert_eq!(
                options.fill,
                matches!(tool, Tool::Rect | Tool::Ellipse),
                "{tool:?}"
            );
        }
    }

    #[test]
    fn tools_without_style_show_only_a_hint() {
        for tool in [Tool::Select, Tool::Blur, Tool::Pixelate] {
            let options = options_for(tool);
            assert!(options.hint.is_some(), "{tool:?}");
            let without = Options {
                hint: None,
                ..options
            };
            assert_eq!(without, Options::default(), "{tool:?}");
        }
    }

    #[test]
    fn text_has_a_size_and_crop_has_its_buttons() {
        assert!(options_for(Tool::Text).text_size);
        assert!(options_for(Tool::Crop).crop);
        assert!(!options_for(Tool::Marker).width);
    }
}
