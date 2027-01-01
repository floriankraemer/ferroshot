# A first tour

This page walks through the three places you work in: the start screen, the editor and the region overlay.
[Features](features.md) lists every function, and [Screen recording](recording.md) covers videos.

## The start screen

![The start screen in the dark theme: the Screenshot and Recording switch, the delay and options buttons, and one card each for Full screen, Active window, Window under cursor and Rectangular region](assets/screenshots/launcher.png)

While no capture is open, the window shows one card per capture mode.
A click on a card takes the screenshot at once.
The card of the mode you used last has corner marks and also shows the shortcut that repeats it.

The bar at the top holds these controls:

| Control | What it does |
| --- | --- |
| **Screenshot** / **Recording** | Switches what the cards and buttons do |
| Delay (**No delay**) | A slider from 0 to 60 seconds, quick values 0, 3, 5 and 10, and for screenshots **On click** |
| Options (the sliders icon) | For screenshots: pointer, window decorations, window shadow, **Quit after saving or copying**. For recordings: pointer highlight, click animation, click sound, pressed keys |
| **More** (three dots) | **Open recording project…**, **Export with effects…**, **Settings**, **Quit**. Once a capture is saved, also **Copy file path**, **Open containing folder** and **Open with…** |
| Gear | Opens the settings |

With one monitor there are four cards.
With several monitors, **Full screen** is called **All monitors** and a fifth card, **Current monitor**, takes only the monitor with the Ferroshot window.

A delayed screenshot keeps the window on screen with the seconds left and a **Cancel** button.
The window hides at the moment the picture is taken.

## The editor

![The editor with a screenshot of a web page marked up with a red rectangle, a red arrow, a text label, step markers, a yellow highlighter stroke and a pixelated token; tool rail on the left, Copy and Save at the bottom right](assets/screenshots/editor.png)

A capture opens in the editor.

- The **tool rail** on the left picks the tool. Each tool has a one-letter [shortcut](features.md#shortcuts).
- The **strip above the image** shows the colour, line width, fill or text size of the tool, and **Undo** and **Redo**.
  The highlighter keeps its own line width, 18 by default.
- The **bar below the image** zooms on the left. On the right are **Discard**, **Copy** and **Save**.

**Copy** puts the image with its annotations on the clipboard, and the button shows a check and **Copied** for a moment.
`Ctrl+C` does the same from anywhere in the main window, except while you type in a text field.
**Save** writes the file with your name template.
The arrow next to it has **Save as…** and, once the file is saved, **Copy file path**, **Open containing folder** and **Open with…**.

The top bar now also has the modes as a row of icons and, at its left end, the button **Take a new screenshot** (`Ctrl+N`).
Picking a mode there only selects it; the button takes the picture.

To move around a large image, scroll, drag with the middle button, or hold `Space` and drag.
`Ctrl` and the scroll wheel zoom.
`Delete` removes the selected shape.
`Esc` steps back, one thing per press: it cancels the text you are typing, the drag, the pending crop or the open popover, then deselects the shape, then returns to the Select tool.
It closes the capture only when you have not changed it.
To throw away an annotated capture, use **Discard**.

## The region overlay

![The region overlay: the screen dimmed around a selected rectangle with resize handles, its size above it, Cancel and Confirm below it, the instructions at the top and a magnifier showing position and colour](assets/screenshots/region-overlay.png)

**Rectangular region** dims the screen so you can drag a rectangle.
The magnifier shows the position and colour under the pointer.
Move or resize the selection with its handles or with the arrow keys: `Shift` resizes, `Ctrl` takes steps of 10 pixels.
**Confirm**, `Enter`, `Space` or a double click takes the picture, and **Cancel** or `Esc` leaves.
Before you drag, **Use the last region** restores the previous rectangle.
When you record, the button reads **Record** instead of **Confirm**.
