# Design system

The look and the widgets of Ferroshot are a crate of their own, [egui-theme](https://github.com/floriankraemer/egui-theme), so that other applications can use them too.
Its documentation is the specification that every view of Ferroshot follows:

- [Design system](https://github.com/floriankraemer/egui-theme/blob/main/docs/design-system.md): colours, type, spacing, icons, components, screens, narrow windows, keyboard and words
- [The settings window](https://github.com/floriankraemer/egui-theme/blob/main/docs/settings.md): how settings are organised, and how every kind of row looks and behaves
- [Themes](https://github.com/floriankraemer/egui-theme/blob/main/docs/themes.md): the file format and the derived colours

## What is where

| In `egui-theme` | In `ferroshot-gui` |
| --- | --- |
| Themes and derived colours, icons, fallback fonts | Which icon a tool or mode has, which font a language needs |
| Buttons, menus, sliders, bars, cards, toasts | The views composed from them, and their texts |
| The settings window: side bar, search, group boxes, rows, theme tiles | The pages and groups (`views/settings/registry.rs`) and the rows in them |
| | The diagrams of the capture modes (`views/diagram.rs`) and the region overlay |

## Changing it

Change something that another application would want as well in `egui-theme`, and everything that knows about screenshots here.

1. Change `egui-theme` and check it with `cargo run --example gallery`.
2. To try it in Ferroshot, add this to the `Cargo.toml` of the workspace, without committing it:

   ```toml
   [patch."https://github.com/floriankraemer/egui-theme"]
   egui-theme = { path = "../egui-theme" }
   ```

3. Tag a release of `egui-theme`, and change the `tag` in `crates/ferroshot-gui/Cargo.toml`.
