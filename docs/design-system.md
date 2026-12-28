# Design system

This page specifies the look and feel of Ferroshot completely enough to rebuild it in another project, with any UI toolkit.
It is written for a developer or a coding agent who has not seen the app.
All values are taken from the shipped code of version 0.4.0.

> **If you are an agent building a new UI from this page:** treat every number and colour here as a requirement, not as inspiration.
> Work in the order of [Building it in a new project](#building-it-in-a-new-project) and finish with the [acceptance checklist](#acceptance-checklist).
> Where this page is silent, reuse the closest component described here instead of inventing a new one.

![The start screen: a quiet dark window with one row of cards and a thin bar above it](assets/screenshots/launcher.png)

![The editor: tool rail on the left, properties strip above the canvas, action bar below](assets/screenshots/editor.png)

## Character

The interface is a **calm instrument**.
The user's content is the brightest thing on screen, and the controls around it stay flat, small and quiet.

1. **Flat surfaces.** Depth comes from three background steps (`bg`, `panel`, `hi`) and 1 px lines. Only things that float have a shadow. There are no gradients, no glass and no glow.
2. **One accent.** The accent marks what is selected, focused or primary, and nothing else. If two unrelated things on a screen are accent coloured, one of them is wrong.
3. **Red means recording.** The error colour is used for record and stop, and for errors. It is not used for "Discard".
4. **One size of control.** Everything clickable in a row is 32 px high, so rows line up without effort.
5. **Icon and word.** Main actions show both. An action shows only its icon when it is universally known or space is short, and then it always has a tooltip.
6. **Corner brackets are the signature.** The viewfinder brackets mark "this is what will be captured". Use them for that one idea only; see [Corner brackets](#corner-brackets).
7. **Nothing moves by itself.** State changes are instant. Only real activity is animated.

## Units

All sizes are in logical pixels: egui points, CSS `px`, Qt or WPF device independent pixels.
Snap 1 px lines to physical pixels, so they stay sharp on scaled displays.

## Colour

### Palette: what a theme defines

A theme has a base (`dark` or `light`) and exactly twelve colours.

| Colour | Meaning |
| --- | --- |
| `bg` | Deepest surface: canvas, page, text fields |
| `panel` | Bars, cards, popovers |
| `panel_hi` | Buttons and hovered rows |
| `border` | Quiet outlines |
| `text` | Normal text |
| `dim` | Secondary text |
| `accent` | Selection, focus, primary action |
| `error` | Record, stop, errors |
| `faint` | Striped table rows |
| `separator` | Thin lines |
| `selection_bg` | Fill of selected items |
| `selection_text` | Text on that fill |

To give a new product its own brand, change this palette and leave everything else on this page alone.
Usually changing `accent`, `selection_bg` and `selection_text` is enough.

### Tokens: what the interface paints with

Views never read the palette directly.
They use the tokens below, which are computed from the palette so that every theme is readable.

| Token | Dark | Light | Use it for |
| --- | --- | --- | --- |
| `bg` | `#1B1D23` | `#FFFFFF` | Behind content: canvas, start screen, settings page, text fields, segmented track |
| `panel` | `#23262E` | `#F3F4F6` | Bars, side bars, cards, group boxes, popovers, toasts |
| `hi` | `#2D313B` | `#E5E7EB` | Buttons, hovered rows, off switch |
| `border` | `#3A3F4B` | `#D1D5DB` | Quiet outlines: buttons, cards, group boxes |
| `separator` | `#2F333D` | `#E5E7EB` | 1 px lines between rows and between panels |
| `text` | `#D8DEE9` | `#1F2937` | All normal text and icons |
| `dim` | `#969EAF` | `#606773` | Help text, hints, sizes, key chips |
| `control` | `#7F828A` | `#7D8083` | Outlines that must be seen: popovers, off switches, swatches, slider tracks, hovered buttons |
| `accent` | `#38BDF8` | `#0284C7` | Primary fill, selected outline, focus ring, slider fill |
| `accent-hover` | `#55C3F5` | `#0774AD` | Hovered primary button |
| `on-accent` | `#000000` | `#000000` | Text and icons on `accent` |
| `accent-text` | `#38BDF8` | `#026A9F` | Accent as text or small icon, links |
| `error` | `#F87171` | `#DC2626` | Record and stop buttons, recording marks |
| `error-hover` | `#F28587` | `#BA2729` | Hovered danger button |
| `on-error` | `#000000` | `#FFFFFF` | Text and icons on `error` |
| `error-text` | `#F87171` | `#C62222` | Error messages and icons |
| `warning` | `#FFB454` | `#9A3412` | Warning icons, paused state |
| `selected-bg` | `#2B4C63` | `#BAE6FD` | Fill of the selected segment, tool or page |
| `selected-text` | `#F1F5F9` | `#0F172A` | Text and icon on `selected-bg` |
| `tint` | `#295067` | `#B0D5E9` | Fill of the taken area in a diagram |
| `record-tint` | `#453239` | `#EFD3D5` | Status bar while recording |
| `paused-tint` | `#4F4236` | `#E1CEC8` | Reserved for a paused background; the app does not paint it today |

There is one more colour, **`strong`**: pure white on dark themes and pure black on light ones.
It is the colour of headings and of emphasised labels.

Rules for using them:

- Never write a colour value in a view. Use a token.
- Text is only ever `text`, `dim`, `strong`, `accent-text`, `error-text`, `warning`, or the `on-*` or `selected-text` colour that belongs to the fill below it.
- Never use `accent` or `error` for text on a surface. Their `-text` variants have the higher contrast.
- Never use `border` as the only sign that a control exists. Use `control` for that.
- Never say something with colour alone. A selected swatch also has a check, an error also has an icon.

### Deriving the tokens

The rules guarantee WCAG AA: **4.5:1 for text** and **3:1 for control outlines, accent and error**, against `bg`, `panel` and `panel_hi` at the same time.

- `mix(a, b, t)` interpolates each 8-bit sRGB channel and rounds.
- `ensure(colour, surfaces, ratio)` moves the colour towards black on light themes, or towards white on dark ones, in steps of 5 % until it reaches the ratio on all surfaces. A theme counts as light when the relative luminance of `bg` is above 0.18.
- `ink(fill)` picks whichever of `bg`, `text`, black and white has the highest contrast with the fill.

This is a complete reference implementation in JavaScript.
It turns a palette into the token table above.

```js
const parse = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const format = (rgb) => "#" + rgb.map((v) => v.toString(16).padStart(2, "0")).join("");
const mix = (a, b, t) => a.map((v, i) => Math.round(v + (b[i] - v) * t));
const BLACK = [0, 0, 0];
const WHITE = [255, 255, 255];

function luminance(rgb) {
  const [r, g, b] = rgb.map((v) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a, b) {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

function ensure(colour, surfaces, ratio) {
  const pole = luminance(surfaces[0]) > 0.18 ? BLACK : WHITE;
  for (let step = 0; step <= 20; step++) {
    const candidate = mix(colour, pole, step / 20);
    if (surfaces.every((s) => contrast(candidate, s) >= ratio)) return candidate;
  }
  return pole;
}

export function deriveTokens(theme) {
  const p = Object.fromEntries(
    Object.entries(theme).filter(([, v]) => v.startsWith("#")).map(([k, v]) => [k, parse(v)]),
  );
  const surfaces = [p.bg, p.panel, p.panel_hi];
  const ink = (fill) =>
    [p.bg, p.text, BLACK, WHITE].reduce((a, b) => (contrast(fill, b) >= contrast(fill, a) ? b : a));
  const light = theme.base === "light";
  const text = ensure(p.text, surfaces, 4.5);
  const accent = ensure(p.accent, surfaces, 3);
  const error = ensure(p.error, surfaces, 3);
  const warning = ensure(parse(light ? "#9A3412" : "#FFB454"), surfaces, 4.5);
  const tokens = {
    bg: p.bg, panel: p.panel, hi: p.panel_hi, border: p.border, separator: p.separator,
    text,
    dim: ensure(p.dim, surfaces, 4.5),
    control: ensure(p.border, surfaces, 3),
    accent,
    "accent-hover": mix(accent, p.text, 0.18),
    "on-accent": ink(accent),
    "accent-text": ensure(p.accent, surfaces, 4.5),
    error,
    "error-hover": mix(error, text, 0.18),
    "on-error": ink(error),
    "error-text": ensure(p.error, surfaces, 4.5),
    warning,
    "selected-bg": p.selection_bg,
    "selected-text": ensure(p.selection_text, [p.selection_bg], 4.5),
    tint: mix(p.panel, accent, 0.28),
    "record-tint": mix(p.panel, error, 0.16),
    "paused-tint": mix(p.panel, warning, 0.2),
    strong: light ? BLACK : WHITE,
  };
  return Object.fromEntries(Object.entries(tokens).map(([k, v]) => [k, format(v)]));
}
```

All 29 palettes are in the [appendix](#appendix-all-palettes).

## Type

| Role | Size | Colour | Used for |
| --- | --- | --- | --- |
| Countdown | 72 | `text` | The number of a countdown or an export percentage |
| Screen title | 20 | `text` on the start screen, `strong` on the stage | One per screen, centred |
| Page heading | 18 | `strong` | Title of a settings page |
| Status | 16 | `strong` | The state in the status bar |
| Body and button | 14 | `text` | Everything else |
| Group heading | 14 | `strong` | Above a group box |
| Small | 12 | `dim` | Help text, hints, key chips, dimensions |

- The font is **Ubuntu Light** (weight 300), for every size. Its light strokes are a large part of the look.
- **There is no bold.** Emphasis is the `strong` colour, not a heavier weight.
- Line height is 1.15, so 14 px text takes 16 px and 12 px text takes 14 px.
- Never go below 12 px. Do not use letter spacing, all capitals or italics.
- Numbers that change in place get a column of fixed width (44 px for a percentage), so that neighbours do not move.
- For Chinese and Japanese, fall back to a system font: Noto Sans CJK, Microsoft YaHei or PingFang SC, and Noto Sans CJK JP, Yu Gothic UI or Hiragino Sans. The two languages need different fonts.

## Space, shape and depth

| Name | Value | Use |
| --- | --- | --- |
| Content padding | 12 | Inside every window, bar, card, popover, toast and group box. Never another value |
| Gap | 8 | Between controls, and between an icon and its label |
| Tight gap | 4 | Between a name and its help on a card, between key chips, between swatches |
| Hairline gap | 2 | Between segments, tools, and entries of a side bar |
| Section gap | 16 | Between title, content and footer actions; between a label and its control |
| Control height | 32 | Buttons, fields, lists, menu entries, tools |
| Control radius | 6 | Buttons, fields, segments, side bar entries |
| Box radius | 8 | Cards, group boxes, popovers, toasts, segmented tracks |
| Chip radius | 4 | Key chips, badges, hovered menu entries |
| Line | 1 | Every outline and separator |
| Strong line | 2 | Focus ring, and the outline of a selected tile |

Only popovers, menus, tooltips, toasts and other floating panels have a shadow: offset 6 right and 10 down, blur 8, black at 38 % on dark themes and 10 % on light ones.
A floating panel also has a 1 px `control` outline, so it stays visible on any background.

## Icons

- Use [Lucide](https://lucide.dev) (ISC licence) and nothing else. Never draw your own glyphs, and never use text characters or emoji as arrows or marks.
- Sizes: **16** in buttons, menus and rows, **20** in the tool rail, the stage and toasts, **14** inside a swatch.
- Keep the 24 unit view box and stroke width 2, and scale the whole icon.
- An icon always has the colour of the text beside it.
- One concept has one icon in the whole product:

| Concept | Lucide name | Concept | Lucide name |
| --- | --- | --- | --- |
| Settings | `settings` | Options | `sliders-horizontal` |
| More | `ellipsis` | Opens a list | `chevron-down`, `chevron-up` |
| Save | `save` | Save as | `file-down` |
| Copy | `copy` | Copy path | `link` |
| Open folder | `folder-open` | Open with | `external-link` |
| Confirm, done | `check` | Cancel, close, clear | `x` |
| Discard | `trash` | Revert | `rotate-ccw` |
| Undo | `undo-2` | Redo | `redo-2` |
| Delay | `timer` | Previous one | `history` |
| Record | `circle-dot` | Stop | `circle-stop` |
| Pause | `pause` | Resume | `play` |
| Search | `search` | Refresh | `refresh-cw` |
| Information | `info` | Warning | `triangle-alert` |
| Error | `circle-alert` | Success | `circle-check` |
| Busy | `loader-circle` | Theme, custom colour | `palette` |
| Zoom | `zoom-in`, `zoom-out` | Fit to window | `maximize` |

## States

Every interactive component has these states, and they look the same everywhere.

| State | Look |
| --- | --- |
| Hovered | Fill `hi` or outline `control`; filled buttons take their `-hover` colour. The size never changes |
| Pressed | Fill `border` |
| Selected | Fill `selected-bg`, 1 px `accent` outline, content `selected-text` |
| Focused by keyboard | 2 px `accent` ring, 2 px outside the component. Side bar entries and tiles draw it inside |
| Disabled | The whole component at 45 % opacity. Its tooltip still works and says why it is disabled |

Do not animate changes between states.

## Components

### Button

Height 32, horizontal padding 12, radius 6, icon 16, gap 8, optional trailing chevron.

| Kind | Fill | Outline | Content | Use |
| --- | --- | --- | --- | --- |
| Normal | `hi` | `border` | `text` | Secondary actions |
| Primary | `accent` | same as fill | `on-accent` | What the user came to do |
| Danger | `error` | same as fill | `on-error` | Record and stop only |
| Ghost | none | none | `text` | Icon buttons, and actions that should step back |

- An icon-only button is a 32 × 32 ghost button. It needs a tooltip and an accessible name.
- A tooltip shows the name of the action and then its shortcut in `strong`. Buttons whose label says everything have a tooltip only when they have a shortcut.
- One primary button per screen is the rule. Two are allowed when both really are the main result, like **Copy** and **Save** in the editor.
- After a success that has no other visible effect, the button itself confirms it for a moment: **Copy** becomes a check with **Copied**.

### Split button

A primary button and a 32 px wide chevron button, 1 px apart, square where they meet.
The main part does the usual thing at once, and the chevron opens a menu with its variants.
Never hide the usual action behind the menu.

### Segmented control

For two to six exclusive choices that should all be visible.

- Track: fill `bg`, 1 px `border`, radius 8, 3 px inside padding, 34 high in total.
- Segments: 28 high, at least 32 wide, padding 8, radius 6, 2 px apart. The selected one has the selected look.
- The arrow keys move the focus between the segments and wrap around.
- When space is short, only the selected segment keeps its name.

### Switch

36 × 20, radius 10, knob diameter 12 with its centre 10 px from the end.
Off: fill `hi`, outline and knob `control`.
On: fill and outline `accent`, knob `on-accent`.
Use a switch for every on/off setting. There are no checkboxes.

### Slider

A track 4 px high in `control`, filled from the left with `accent`, and a 16 px round handle with a 2 px `accent` ring and a `panel` centre.
The value stands to the right, right-aligned, in a column at least 44 px wide.
Track widths are 140 in settings and in the editor, 190 in a popover and 96 in a narrow side panel.
Offer frequent values as a segmented control below the slider.

### Text field and list

32 high, radius 6, 1 px `border` outline, `control` when hovered, `accent` when focused.
A text field has fill `bg`, a drop-down list has fill `hi` and a chevron on the right.
Both are 248 wide in settings rows.
A search field has the `search` icon in `dim` on the left and a clear button on the right once it has text.

### Swatch

A 24 px circle with a 1 px `control` outline, 4 px apart.
The selected one has a 2 px `accent` ring, 3 px outside, and a 14 px check in black or white, whichever is readable.
The last swatch is the custom colour, shown as a palette icon until one is chosen.

The colours offered are red `#E5484D`, orange `#F76B15`, yellow `#FFD60A`, green `#30A46C`, blue `#0090FF`, purple `#8E4EC6`, black `#111111` and white `#FFFFFF`.

### Key chip

20 high, 6 px side padding, radius 4, fill `panel`, 1 px `border` outline, 12 px text in `dim`.
One chip holds the whole combination, for example **Ctrl+N**.

### Menu and popover

A **menu** is a list of actions and closes when one is chosen.
It is 220 wide or more, with 4 px padding and no gap between entries.
An entry is 32 high with 8 px side padding, a 16 px icon, the label, and the shortcut on the right in small `dim` text.
A separator groups related entries.
Disabled entries stay in place, followed by one small line that says when they become available.

A **popover** holds options and stays open until a click outside or `Esc`.
It is 320 wide with 12 px padding.

### Setting row

The name is on the left with one optional help line below it (12 px, `dim`, 2 px apart), and the control is on the right, 16 px away.
Without help text the name is centred on the control.
When less than 112 px is left for the name, the control moves below it.

### Group box

A heading in `strong`, 8 px, then a box with fill `panel`, 1 px `border` outline, radius 8 and 12 px side padding.
Rows have 10 px above and below and a 1 px `separator` line between them.
A row that depends on the one above it is indented by 16 px.
When it does not apply, its name turns `dim` and its control is disabled, but it does not disappear.
Information and warnings are rows too: a 16 px icon and small text.

![Settings page with group boxes: sliders, switches and colour fields, dependent rows indented](assets/screenshots/settings-effects.png)

### Card

For choosing what to do next, where a picture explains more than words.

- Fill `panel`, 1 px `border` outline, radius 8, padding 12. Hovered: fill `hi`, outline `control`.
- From top to bottom, all centred: a diagram 140 × 72, 12 px, name (14, `text`), 4 px, one line of help (12, `dim`), at least 8 px, key chips at the bottom.
- All cards of a row have the same width and the height of the tallest one. They are 12 px apart from a width of 960, and 8 px below that.
- The row is centred and at most 1080 wide.
- A click does the thing. There is no second step.
- The card used last has [corner brackets](#corner-brackets) and additionally shows the shortcut that repeats it.

### Diagram

A small schematic on a 140 × 72 grid.
Objects are rectangles with fill `panel` and a 1 px `control` outline.
The one the action is about has fill `tint` and a 2 px `accent` outline.
A free selection has a dashed 2 px outline (4 on, 3 off) and 6 px square handles in the corners.
Draw what the action affects, not a metaphor for it.

### Corner brackets

Four rounded corner marks, 3 px thick, drawn just inside a rectangle.
On cards and on the stage the arms are 16 px long with radius 8.
Around a selection on screen they are 22 px long, almost square, and sit 3 px outside the frame.
Their colour is the tone of the situation: `accent`, `error` while recording, `warning` while paused.

### Toast

Bottom right, 12 px from the edges and above the action bar.
At most 420 wide, floating panel look, padding 12.
A 20 px icon (`circle-check` in `accent-text` or `circle-alert` in `error-text`), wrapping text and a close button.
Information disappears after 4 seconds, errors after 8.
If the message names a folder, the toast has a button that opens it.

### Progress

A bar 8 px high in the tone of the situation, 160 wide in the status bar and 240 in a footer, always with a percentage in words next to it.
When the duration is unknown, a turning `loader-circle` stands next to a sentence that says what is happening.

## Screens

### Main window

1100 × 720 at first, 560 × 420 at least.

1. **Top bar** (58 high, `panel`): what to do on the left, menus and settings on the right.
2. **Content** (`bg`).
3. **Action bar** (56 high, `panel`), only when there is something to act on.

A 1 px `separator` line divides the parts.

**Start screen.** One question as the title, one row of cards, centred in both directions.
Do not add a welcome text, a tour or a list of recent items.

**Editor.** The content is in the middle, on `bg`, 12 px from the edges, with a 1 px `border` outline and no shadow.

- Tool rail on the left: 48 wide, tools 32 × 32 with 20 px icons, 2 px apart, grouped by 1 px lines. It changes to two columns when the window is too low.
- Properties strip above the content: 48 high for every tool, so that the content never jumps. It shows the icon and name of the tool, then only the settings this tool has, and undo and redo on the right.
- Action bar: view controls on the left, results on the right in the order **Discard** (ghost), a line, **Copy** (primary), **Save** (primary split button).

**Stage.** While something is running, it replaces the whole window content, so that no control is visible that cannot be used.
The status bar has a 3 px line in the tone of the situation at its top edge, an icon or pulsing dot with the state in words on the left, and only the controls that work now on the right.
While recording, the bar itself has the fill `record-tint`.
The middle shows what is being captured inside corner brackets, at most 440 wide.

### Settings window

960 × 640 at first, 600 × 420 at least.

- Side bar on the left, 216 wide, fill `panel`: search on top, then pages with icon and name (32 high, 2 px apart, 10 px side padding), and at the bottom a small note that changes apply at once.
- Page on the right, fill `bg`: heading, then group boxes, at most 760 wide.
- There are no **OK** or **Apply** buttons. Every change applies and is stored at once.
- Search shows matching groups of all pages, titled **Page › Group**, and dims the pages without a match.
- Themes are chosen from tiles at least 132 wide and 76 high, each painted in its own colours.

![Settings page: side bar with search and pages, group boxes with fields, lists and buttons](assets/screenshots/settings-recording.png)

### Task window

For one task with options and a result, such as an export: 960 × 640 at first, 480 × 480 at least.
The preview is on the left on `bg`, the controls on the right in a panel 320 wide, or 360 from a window width of 860.
Below a width of 680 the preview moves above the controls.
The footer has the status or a decision on the left, and **Close** and the primary button on the right.

![Task window: large preview on the left, controls on the right, footer with the primary button](assets/screenshots/export-recording.png)

### Overlay

For picking an area of the screen.

- Everything outside the selection is dimmed with black at 55 %.
- The selection has a 1 px `accent` frame with a 3 px dark halo outside, corner brackets, and 10 px square handles with a black outline in the middle of its edges.
- A badge with the size stands above the top left corner, 6 px away. **Cancel** and **Confirm** stand below the selection, 10 px away.
- Floating parts look for a free place: they move inside or to the other side rather than leave the screen or cover each other.
- The instructions are one sentence in a floating panel at the top.

![Overlay: dimmed screen, bright selection with brackets and handles, size badge, two buttons and a magnifier](assets/screenshots/region-overlay.png)

## Narrow windows and long texts

Texts in other languages are often 30 to 60 % longer than in English.
The layout must cope with that without clipping, overlapping or wrapping a bar.

- **Bars drop labels, they never wrap.** Give the labels of a row a fixed order of importance. Measure the row, and leave out the least important labels one after another until it fits. A dropped label becomes the tooltip.
- Example, top bar: first the long button text becomes a short one, then the name of the selected mode goes, then the text of the delay, then the names of the main switch.
- Example, action bar: first the image size goes, then the word **Discard**. **Copy** and **Save** always keep their words.
- Never shorten a label with an ellipsis. Only values such as file names and list entries may be shortened.
- Help text, notes, toasts and side bar entries wrap. Cards grow with their text, all to the same height.
- Languages without spaces break anywhere, so balance centred lines to avoid a single character on the last one.
- Test every screen in the longest language at the smallest window size. In Ferroshot that is usually German, French or Ukrainian.

## Motion

- No transitions on hover, selection, menus or pages.
- Recording: a 12 px dot whose opacity swings between 100 % and 35 % in 1.6 seconds.
- Busy: `loader-circle` turns once per second.
- Redraw at most 30 times per second, and not at all when the window is minimised.
- On the web, turn both animations off for `prefers-reduced-motion`.

## Keyboard and accessibility

- Everything can be reached and used with the keyboard, in reading order, and the focus ring is always visible.
- Frequent actions have shortcuts. They are shown in tooltips, in menus and on cards, and always come from the current key map, never from a fixed text.
- **`Esc` steps back one thing per press**: first the open popover, then the drag or text entry, then the selection, and the window last. It never throws away work.
- `Enter` confirms, and on a focused button it presses that button.
- Single letter shortcuts are off while a text field has the focus.
- Every control has a name and a role for screen readers: segments and swatches are radio buttons, switches are switches, side bar pages are tabs. An icon-only button is named by its tooltip.
- The smallest target is 20 px high (switch, slider). Everything else is 24 px or more.

## Words

- Sentence case everywhere: **Take a new screenshot**, not **Take A New Screenshot**.
- Buttons are verbs, and they name the result: **Copy**, **Save**, **Choose folder…**. Never **OK** or **Yes**.
- An ellipsis (…) means that the action asks for something more before it happens.
- The same thing has the same name in the interface, in the settings and in the manual.
- Help text is one short sentence about the effect, with a full stop. Labels have no full stop.
- An error says what happened and what to do next, in plain words and without a code.
- When something is not possible, say why, at the place where the user looks for it.
- Keep the established form of address per language. German uses "Sie".
- No text is written in a view. Every text comes from a catalog, with placeholders and plural forms.

## CSS implementation

The following style sheet implements the components for a web, Electron or Tauri project.
It uses the class prefix `ui-`.
Other toolkits should reproduce the same measurements.

```css
@import url("https://fonts.googleapis.com/css2?family=Ubuntu:wght@300&display=swap");

:root,
[data-theme="dark"] {
  color-scheme: dark;
  --bg: #1b1d23;
  --panel: #23262e;
  --hi: #2d313b;
  --border: #3a3f4b;
  --separator: #2f333d;
  --text: #d8dee9;
  --dim: #969eaf;
  --control: #7f828a;
  --accent: #38bdf8;
  --accent-hover: #55c3f5;
  --on-accent: #000000;
  --accent-text: #38bdf8;
  --error: #f87171;
  --error-hover: #f28587;
  --on-error: #000000;
  --error-text: #f87171;
  --warning: #ffb454;
  --selected-bg: #2b4c63;
  --selected-text: #f1f5f9;
  --tint: #295067;
  --record-tint: #453239;
  --paused-tint: #4f4236;
  --strong: #ffffff;
  --shadow: 6px 10px 8px rgb(0 0 0 / 38%);
}

[data-theme="light"] {
  color-scheme: light;
  --bg: #ffffff;
  --panel: #f3f4f6;
  --hi: #e5e7eb;
  --border: #d1d5db;
  --separator: #e5e7eb;
  --text: #1f2937;
  --dim: #606773;
  --control: #7d8083;
  --accent: #0284c7;
  --accent-hover: #0774ad;
  --on-accent: #000000;
  --accent-text: #026a9f;
  --error: #dc2626;
  --error-hover: #ba2729;
  --on-error: #ffffff;
  --error-text: #c62222;
  --warning: #9a3412;
  --selected-bg: #bae6fd;
  --selected-text: #0f172a;
  --tint: #b0d5e9;
  --record-tint: #efd3d5;
  --paused-tint: #e1cec8;
  --strong: #000000;
  --shadow: 6px 10px 8px rgb(0 0 0 / 10%);
}

*, *::before, *::after { box-sizing: border-box; }

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font: 300 14px/1.15 Ubuntu, "Noto Sans", system-ui, sans-serif;
  font-synthesis: none;
}

:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
.ui-strong { color: var(--strong); }
.ui-small { color: var(--dim); font-size: 12px; }
.ui-icon { flex: none; width: 16px; height: 16px; }
.ui-icon-large { width: 20px; height: 20px; }

/* Bars */
.ui-bar { display: flex; align-items: center; gap: 8px; padding: 12px; background: var(--panel); }
.ui-bar-top { border-bottom: 1px solid var(--separator); }
.ui-bar-bottom { border-top: 1px solid var(--separator); }
.ui-bar-space { flex: 1; }
.ui-bar-line { width: 1px; height: 20px; background: var(--border); }

/* Buttons */
.ui-button {
  display: inline-flex; align-items: center; justify-content: center; gap: 8px;
  height: 32px; padding: 0 11px; border: 1px solid var(--border); border-radius: 6px;
  background: var(--hi); color: var(--text); font: inherit; white-space: nowrap;
}
.ui-button:hover { border-color: var(--control); }
.ui-button:active { background: var(--border); }
.ui-button:disabled { opacity: 0.45; pointer-events: none; }
.ui-button-primary, .ui-button-primary:active { background: var(--accent); border-color: var(--accent); color: var(--on-accent); }
.ui-button-primary:hover { background: var(--accent-hover); border-color: var(--accent-hover); }
.ui-button-danger, .ui-button-danger:active { background: var(--error); border-color: var(--error); color: var(--on-error); }
.ui-button-danger:hover { background: var(--error-hover); border-color: var(--error-hover); }
.ui-button-ghost { background: transparent; border-color: transparent; }
.ui-button-ghost:hover { background: var(--hi); border-color: var(--border); }
.ui-button-icon { width: 32px; padding: 0; }
.ui-button[aria-pressed="true"] { background: var(--selected-bg); border-color: var(--accent); color: var(--selected-text); }
.ui-split { display: inline-flex; gap: 1px; }
.ui-split > :first-child { border-radius: 6px 0 0 6px; }
.ui-split > :last-child { border-radius: 0 6px 6px 0; }

/* Segmented control: a radiogroup of buttons with role="radio" */
.ui-segments { display: inline-flex; gap: 2px; padding: 2px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg); }
.ui-segment {
  display: inline-flex; align-items: center; justify-content: center; gap: 8px;
  height: 28px; min-width: 32px; padding: 0 7px; border: 1px solid transparent; border-radius: 6px;
  background: transparent; color: var(--text); font: inherit; white-space: nowrap;
}
.ui-segment:hover { background: var(--hi); }
.ui-segment[aria-checked="true"] { background: var(--selected-bg); border-color: var(--accent); color: var(--selected-text); }

/* Switch: a button with role="switch" */
.ui-switch { position: relative; flex: none; width: 36px; height: 20px; padding: 0; border: 1px solid var(--control); border-radius: 10px; background: var(--hi); }
.ui-switch::after { content: ""; position: absolute; top: 3px; left: 3px; width: 12px; height: 12px; border-radius: 50%; background: var(--control); }
.ui-switch[aria-checked="true"] { border-color: var(--accent); background: var(--accent); }
.ui-switch[aria-checked="true"]::after { left: 19px; background: var(--on-accent); }
.ui-switch:disabled { opacity: 0.45; }

/* Slider: set --value to the filled share from 0 to 1 */
.ui-slider { appearance: none; width: 140px; height: 20px; margin: 0; background: transparent; }
.ui-slider::-webkit-slider-runnable-track {
  height: 4px; border-radius: 2px;
  background: linear-gradient(to right, var(--accent) calc(8px + var(--value) * (100% - 16px)), var(--control) 0);
}
.ui-slider::-webkit-slider-thumb { appearance: none; width: 16px; height: 16px; margin-top: -6px; border: 2px solid var(--accent); border-radius: 50%; background: var(--panel); }
.ui-slider::-moz-range-track { height: 4px; border-radius: 2px; background: var(--control); }
.ui-slider::-moz-range-progress { height: 4px; border-radius: 2px; background: var(--accent); }
.ui-slider::-moz-range-thumb { box-sizing: border-box; width: 16px; height: 16px; border: 2px solid var(--accent); border-radius: 50%; background: var(--panel); }
.ui-value { min-width: 44px; text-align: right; }

/* Fields */
.ui-field { height: 32px; padding: 0 11px; border: 1px solid var(--border); border-radius: 6px; background: var(--bg); color: var(--text); font: inherit; }
.ui-field:hover { border-color: var(--control); }
.ui-field:focus { border-color: var(--accent); outline: none; }
.ui-field::placeholder { color: var(--dim); opacity: 1; }

/* Swatches: set --swatch to the colour */
.ui-swatch { display: inline-grid; place-items: center; width: 24px; height: 24px; padding: 0; border: 1px solid var(--control); border-radius: 50%; background: var(--swatch, var(--panel)); }
.ui-swatch[aria-checked="true"] { box-shadow: 0 0 0 2px var(--panel), 0 0 0 4px var(--accent); }

/* Key chip */
.ui-key { display: inline-flex; align-items: center; height: 20px; padding: 0 5px; border: 1px solid var(--border); border-radius: 4px; background: var(--panel); color: var(--dim); font: inherit; font-size: 12px; }

/* Floating panels */
.ui-float { padding: 11px; border: 1px solid var(--control); border-radius: 8px; background: var(--panel); box-shadow: var(--shadow); }
.ui-popover { width: 320px; }
.ui-toast { display: flex; gap: 8px; max-width: 420px; }
.ui-menu { min-width: 220px; padding: 4px; }
.ui-menu-item { display: flex; align-items: center; gap: 8px; width: 100%; height: 32px; padding: 0 8px; border: 0; border-radius: 4px; background: transparent; color: var(--text); font: inherit; }
.ui-menu-item:hover, .ui-menu-item:focus-visible { background: var(--hi); }
.ui-menu-item:disabled { opacity: 0.45; }
.ui-menu-item > .ui-small { margin-left: auto; padding-left: 8px; }

/* Group box and setting row */
.ui-group-title { margin: 0 0 8px; color: var(--strong); font: inherit; }
.ui-group { margin-bottom: 16px; padding: 0 11px; border: 1px solid var(--border); border-radius: 8px; background: var(--panel); }
.ui-row { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 52px; padding: 10px 0; }
.ui-row + .ui-row { border-top: 1px solid var(--separator); }
.ui-row-sub { padding-left: 16px; }
.ui-row-name > .ui-small { display: block; margin-top: 2px; }

/* Side bar entry: role="tab" */
.ui-page { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 32px; margin-bottom: 2px; padding: 4px 9px; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--text); font: inherit; text-align: left; }
.ui-page:hover { background: var(--hi); }
.ui-page:focus-visible { outline-offset: -2px; }
.ui-page[aria-selected="true"] { background: var(--selected-bg); border-color: var(--accent); color: var(--selected-text); }

/* Cards */
.ui-cards { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 12px; width: 100%; max-width: 1080px; margin: 0 auto; }
.ui-card { position: relative; display: flex; flex-direction: column; align-items: center; min-width: 0; padding: 11px; border: 1px solid var(--border); border-radius: 8px; background: var(--panel); color: var(--text); font: inherit; text-align: center; }
.ui-card:hover, .ui-card:focus-visible { background: var(--hi); border-color: var(--control); }
.ui-card > .ui-diagram { width: 140px; max-width: 100%; height: auto; margin-bottom: 12px; }
.ui-card > .ui-small { margin: 4px 0 8px; }
.ui-card > .ui-keys { display: flex; gap: 4px; margin-top: auto; }

/* Corner brackets: put on any positioned element, set --tone to change the colour */
.ui-brackets::before {
  --corner: linear-gradient(#000 0 0);
  content: ""; position: absolute; inset: -1px; border: 3px solid var(--tone, var(--accent)); border-radius: 9.5px; pointer-events: none;
  mask: var(--corner) 0 0 / 17.5px 17.5px, var(--corner) 100% 0 / 17.5px 17.5px, var(--corner) 0 100% / 17.5px 17.5px, var(--corner) 100% 100% / 17.5px 17.5px;
  mask-repeat: no-repeat;
}

/* Motion */
@keyframes ui-pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.35; } }
@keyframes ui-spin { to { transform: rotate(1turn); } }
.ui-dot { width: 12px; height: 12px; border-radius: 50%; background: var(--error); animation: ui-pulse 1.6s ease-in-out infinite; }
.ui-busy { animation: ui-spin 1s linear infinite; }
@media (prefers-reduced-motion: reduce) { .ui-dot, .ui-busy { animation: none; } }
```

Paddings in the style sheet are 1 px smaller than in the text where the outline is part of the box.
Ship the font with the product instead of loading it from Google when it must work offline or must not contact third parties.

This is the start screen with these classes:

```html
<header class="ui-bar ui-bar-top">
  <div class="ui-segments" role="radiogroup" aria-label="What to capture">
    <button class="ui-segment" role="radio" aria-checked="true">Screenshot</button>
    <button class="ui-segment" role="radio" aria-checked="false" tabindex="-1">Recording</button>
  </div>
  <span class="ui-bar-space"></span>
  <button class="ui-button">Settings</button>
</header>
<main style="padding: 12px">
  <h1 style="margin: 0 0 16px; font-size: 20px; font-weight: 300; text-align: center">What do you want to capture?</h1>
  <div class="ui-cards">
    <button class="ui-card ui-brackets">
      <svg class="ui-diagram" viewBox="0 0 140 72" aria-hidden="true">
        <rect x="27" y="6" width="86" height="58" rx="4" fill="var(--tint)" stroke="var(--accent)" stroke-width="2" />
      </svg>
      <span>Full screen</span>
      <span class="ui-small">The whole screen</span>
      <span class="ui-keys"><kbd class="ui-key">Ctrl+N</kbd><kbd class="ui-key">Ctrl+1</kbd></span>
    </button>
    <button class="ui-card">
      <svg class="ui-diagram" viewBox="0 0 140 72" aria-hidden="true">
        <g fill="var(--panel)" stroke="var(--control)">
          <rect x="27" y="6" width="86" height="58" rx="4" />
          <rect x="37" y="16" width="40" height="28" rx="2" />
        </g>
        <rect x="59" y="28" width="42" height="28" rx="2" fill="var(--tint)" stroke="var(--accent)" stroke-width="2" />
      </svg>
      <span>Active window</span>
      <span class="ui-small">The window in front</span>
      <span class="ui-keys"><kbd class="ui-key">Ctrl+3</kbd></span>
    </button>
  </div>
</main>
```

## egui implementation

For another egui project, copy the code instead of rebuilding it:

| Path in this repository | Contents |
| --- | --- |
| `crates/ferroshot-gui/src/theme.rs`, `theme/colors.rs` | Theme files, metrics, derived tokens, egui visuals |
| `crates/ferroshot-gui/themes/` | The 29 palettes |
| `crates/ferroshot-gui/src/views/widgets/` | All components, including `fit_row`, which drops labels |
| `crates/ferroshot-gui/src/icons.rs`, `third_party/lucide/` | Icons with their licence |
| `crates/ferroshot-gui/src/fonts.rs` | Fallback fonts for Chinese and Japanese |
| `crates/ferroshot-gui/src/views/settings/rows.rs` | Group boxes and setting rows |

The widgets need `egui` 0.38.
`diagram.rs` and `theme.rs` use types and texts of `ferroshot-app`, which you have to replace.
This repository is licensed under the GPL, version 3, and that also applies to code copied from it.

## Building it in a new project

1. **Tokens.** Take over the palette and the derivation, or the two finished token sets. Decide on the accent of the product. Check the contrast in every theme.
2. **Base.** Set up the font, the type sizes and the icon set.
3. **Components.** Build button, segmented control, switch, slider, field, key chip, menu, popover, setting row and group box, each with all [states](#states). Show them together on one test page, in the dark and the light theme.
4. **Frame.** Build the window with its bars and the label dropping.
5. **Screens.** Compose them only from the components. If a screen needs something new, first look whether an existing component can do it.
6. **Check** against the list below.

When mapping a different product onto these screens, ask what its content is, what the one or two results are that people come for, and what they choose before starting.
Content goes on `bg` in the middle, results become primary buttons at the bottom right, and the choice becomes the cards of the start screen.
Leave out everything specific to screenshots, such as the overlay and the diagrams, unless the product has the same idea.

## Acceptance checklist

- [ ] No colour value, font size or text is written directly in a view.
- [ ] The accent appears only on selected, focused and primary elements.
- [ ] There is no bold text, gradient, or shadow on anything that does not float.
- [ ] Every control in a row is 32 px high, and content padding is 12 px everywhere.
- [ ] Every icon is from Lucide and has the colour of its label.
- [ ] Hovered, pressed, selected, focused and disabled look as specified on every component.
- [ ] Text reaches 4.5:1, and control outlines, accent and error reach 3:1, in every theme.
- [ ] Everything works with the keyboard, and `Esc` steps back without losing work.
- [ ] Every icon-only button has a tooltip and an accessible name.
- [ ] Nothing is clipped, overlapped or wrapped in a bar in the longest language at the smallest window size.
- [ ] Settings apply at once, without an **OK** button.
- [ ] A disabled or missing function says why.
- [ ] Nothing moves except the recording dot, busy icon, progress and previews.

## Appendix: all palettes

`dark` is the default, and `light` is its counterpart when the product follows the operating system.
The file format is described in [Themes](themes.md).

| Id | Base | `bg` | `panel` | `panel_hi` | `border` | `text` | `dim` | `accent` | `error` | `faint` | `separator` | `selection_bg` | `selection_text` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `dark` | dark | #1B1D23 | #23262E | #2D313B | #3A3F4B | #D8DEE9 | #8A93A6 | #38BDF8 | #F87171 | #20232A | #2F333D | #2B4C63 | #F1F5F9 |
| `light` | light | #FFFFFF | #F3F4F6 | #E5E7EB | #D1D5DB | #1F2937 | #6B7280 | #0284C7 | #DC2626 | #F9FAFB | #E5E7EB | #BAE6FD | #0F172A |
| `ayu-mirage` | dark | #1F2430 | #1C212B | #2D3343 | #3D4455 | #CCCAC2 | #8A919F | #FFCC66 | #F28779 | #242936 | #2D3343 | #33415E | #FFFFFF |
| `catppuccin-latte` | light | #EFF1F5 | #E6E9EF | #DCE0E8 | #BCC0CC | #4C4F69 | #6C6F85 | #8839EF | #D20F39 | #E9ECF1 | #CCD0DA | #BCC0CC | #2E3047 |
| `catppuccin-mocha` | dark | #1E1E2E | #181825 | #313244 | #45475A | #CDD6F4 | #9399B2 | #CBA6F7 | #F38BA8 | #242436 | #313244 | #45475A | #CDD6F4 |
| `cobalt2` | dark | #193549 | #15232D | #1F4662 | #0D3A58 | #FFFFFF | #9EB4C4 | #FFC600 | #FF628C | #1D3C52 | #234E6D | #0050A4 | #FFFFFF |
| `dracula` | dark | #282A36 | #21222C | #343746 | #44475A | #F8F8F2 | #9AA0BF | #BD93F9 | #FF5555 | #2C2E3B | #3A3D4E | #4A4F6B | #F8F8F2 |
| `everforest-dark` | dark | #2D353B | #232A2E | #3D484D | #4F585E | #D3C6AA | #9DA9A0 | #A7C080 | #E67E80 | #343F44 | #3D484D | #475258 | #E8DFC9 |
| `github-dark` | dark | #0D1117 | #010409 | #21262D | #30363D | #E6EDF3 | #8D96A0 | #58A6FF | #F85149 | #161B22 | #21262D | #1F4470 | #FFFFFF |
| `github-light` | light | #FFFFFF | #F6F8FA | #EAEEF2 | #D0D7DE | #1F2328 | #59636E | #0969DA | #CF222E | #F9FAFB | #D8DEE4 | #B6E3FF | #1F2328 |
| `gruvbox-dark` | dark | #282828 | #3C3836 | #504945 | #665C54 | #EBDBB2 | #A89984 | #83A598 | #FB4934 | #32302F | #504945 | #4F6A6A | #FBF1C7 |
| `gruvbox-light` | light | #FBF1C7 | #F2E5BC | #EBDBB2 | #D5C4A1 | #3C3836 | #7C6F64 | #076678 | #9D0006 | #F5EBC1 | #EBDBB2 | #D5C4A1 | #282828 |
| `high-contrast` | dark | #000000 | #0A0A0A | #1A1A1A | #FFFFFF | #FFFFFF | #D0D0D0 | #FFD400 | #FF6B6B | #111111 | #808080 | #0050B3 | #FFFFFF |
| `kanagawa` | dark | #1F1F28 | #16161D | #2A2A37 | #54546D | #DCD7BA | #938F7E | #7E9CD8 | #FF5D62 | #25252F | #2A2A37 | #2D4F67 | #FFFFFF |
| `monokai` | dark | #272822 | #1E1F1C | #3E3D32 | #49483E | #F8F8F2 | #A59F85 | #A6E22E | #F92672 | #2D2E27 | #3B3C35 | #49483E | #F8F8F2 |
| `night-owl` | dark | #011627 | #01111D | #0B2942 | #1D3B53 | #D6DEEB | #7E97AC | #82AAFF | #EF5350 | #061D30 | #102A44 | #1D3B53 | #FFFFFF |
| `nord-dark` | dark | #2E3440 | #3B4252 | #434C5E | #4C566A | #D8DEE9 | #9AA5B8 | #88C0D0 | #BF616A | #343B4A | #444C5E | #4C6A7A | #ECEFF4 |
| `nord-light` | light | #ECEFF4 | #E5E9F0 | #D8DEE9 | #C0C8D6 | #2E3440 | #66708A | #4C7399 | #B0414C | #E2E6EE | #D3D9E4 | #B4CAE0 | #2E3440 |
| `one-dark` | dark | #282C34 | #21252B | #2C313A | #3E4451 | #ABB2BF | #7F8794 | #61AFEF | #E06C75 | #2C313A | #353B45 | #3E4451 | #E6E9EF |
| `one-light` | light | #FAFAFA | #F0F0F1 | #E5E5E6 | #D3D3D5 | #383A42 | #696C77 | #2F63D0 | #CA1243 | #F3F3F4 | #E0E0E2 | #CFDCF7 | #232428 |
| `palenight` | dark | #292D3E | #232635 | #34394F | #444A66 | #BFC7D5 | #8A91B4 | #C792EA | #FF5370 | #2E3245 | #34394F | #444A6D | #FFFFFF |
| `rose-pine-dawn` | light | #FAF4ED | #F2E9E1 | #EBE0D6 | #DFDAD9 | #464261 | #797593 | #286983 | #A24D68 | #FFFAF3 | #EBE0D6 | #DFDAD9 | #33304A |
| `rose-pine` | dark | #191724 | #1F1D2E | #26233A | #403D52 | #E0DEF4 | #908CAA | #C4A7E7 | #EB6F92 | #1F1D2E | #26233A | #403D52 | #E0DEF4 |
| `solarized-dark` | dark | #002B36 | #073642 | #0F4452 | #586E75 | #93A1A1 | #7C9498 | #268BD2 | #DC322F | #04303B | #0F4452 | #124B5C | #EEE8D5 |
| `solarized-light` | light | #FDF6E3 | #EEE8D5 | #E4DDC8 | #CFC8B0 | #475B62 | #6B7F82 | #1F6FA8 | #C42B28 | #F5EFDC | #E4DDC8 | #BFD9E6 | #475B62 |
| `synthwave-84` | dark | #262335 | #241B2F | #34294F | #495495 | #FFFFFF | #A59EC4 | #FF7EDB | #FE4450 | #2A2139 | #34294F | #463465 | #FFFFFF |
| `tokyo-night` | dark | #1A1B26 | #16161E | #292E42 | #3B4261 | #C0CAF5 | #787C99 | #7AA2F7 | #F7768E | #1F2030 | #292E42 | #33467C | #FFFFFF |
| `vscode-dark` | dark | #1F1F1F | #181818 | #2B2B2B | #3C3C3C | #CCCCCC | #8B8B8B | #3794FF | #F85149 | #252526 | #2B2B2B | #264F78 | #FFFFFF |
| `vscode-light` | light | #FFFFFF | #F8F8F8 | #EEEEEE | #CECECE | #3B3B3B | #6E6E6E | #005FB8 | #C72E0F | #F5F5F5 | #E5E5E5 | #ADD6FF | #1F1F1F |
