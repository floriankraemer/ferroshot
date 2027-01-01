# Changelog

All notable changes to ferroshot are listed here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.4.4] - 2027-01-01

### Changed

- With a capture open, **Take a new screenshot** and **Record** sit at the left end of the top bar instead of the right.
- **Take a new screenshot** is filled with the accent color.

## [0.4.3] - 2027-01-01

There is no 0.4.2 release: its build failed the dependency audit.

### Security

- Update `zbus` for [RUSTSEC-2026-0752](https://rustsec.org/advisories/RUSTSEC-2026-0752).

### Added

- **macOS packages and tests are back.** Releases carry an unsigned `.dmg` for Apple Silicon again.

## [0.4.1] - 2026-12-30

### Security

- Update `zbus` and `zvariant`, which Ferroshot uses on Linux to talk to D-Bus, for [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724), [RUSTSEC-2026-0740](https://rustsec.org/advisories/RUSTSEC-2026-0740) and [RUSTSEC-2026-0741](https://rustsec.org/advisories/RUSTSEC-2026-0741).

### Removed

- **macOS support.** There are no macOS packages or tests any more.
  To use Ferroshot on macOS, build and test it on your own Mac, see [docs/macos.md](docs/macos.md).

## [0.4.0] - 2026-12-26

### Added

- **Include window shadow** now works for window captures.
  Ferroshot draws the shadow itself, on a transparent margin around the window.
- Recordings of all monitors in one video on Linux X11 and Windows.
  The Windows version has not been tried on a real machine yet.
  On Wayland and macOS, **Full screen** says before it starts that this needs a single monitor.

### Changed

- The interface is redesigned.
- The start screen has one card per capture mode; a click takes the screenshot or starts the recording.
- A bar at the top switches between **Screenshot** and **Recording** and holds the delay, the options and the menus.
- The editor has a tool rail on the left, the tool's style above the image, and zoom, **Discard**, **Copy** and **Save** below it.
- Each editor tool has a one-letter shortcut, `Ctrl+N` takes a new screenshot and `Ctrl+Shift+S` is **Save as**.
- **Copy** is a main button next to **Save** and confirms with a check mark.
- A delayed screenshot keeps the window on screen with the seconds left and a **Cancel** button.
- The settings window has a tab list with a new **Effects** tab for pointer, click and key effects, and themes are picked from colour tiles.
- The export window has the preview on the left and the effect settings on the right.
- With one monitor, **Current monitor** is no longer offered; with several, **Full screen** is called **All monitors**.
- Theme colours that are too faint are adjusted so that text and controls stay readable.
- **Full screen** records all monitors, as it does for screenshots, instead of the current one.
- **Current monitor** is the monitor the Ferroshot window is on, for recordings and screenshots.
  While the window is hidden or minimized, and where its position is unknown, it is the monitor under the pointer.
  It is settled when you start, not when the countdown ends.
- Recordings with a larger frame than H.264 level 5.2 allows (36864 macroblocks of 16 x 16 pixels, as in 4096 x 2304) are scaled down; on Linux X11 so are those wider or higher than 4096 pixels.
- The region overlay has **Confirm** and **Cancel** buttons next to the selection.
- In German, the new capture button reads **Neuer Screenshot** instead of **Neue Aufnahme**, which sounded like a recording.
- `Esc` in the editor steps back instead of discarding the capture: it cancels what is in progress, then deselects, then returns to the Select tool, and closes only an unchanged capture.
- The highlighter has its own line width, 18 by default.

### Fixed

- With **On click**, the capture follows the click at once; the stored delay was still waited out.
- Window shortcuts such as `Ctrl+C` keep working while a button has the keyboard focus.
- A countdown names the mode of the capture it waits for.
- A countdown is announced as a notification while the window is minimized.
- German and Spanish texts address the user formally throughout.

## [0.3.1] - 2026-12-26

### Fixed

- Recordings follow the capture mode.
  Before, the **Record** button ignored it and recorded the whole monitor unless a second list, **Record what**, was changed too.

### Added

- Recording of the window under the cursor.

### Changed

- The monitor to record is picked when the countdown ends, not when you click **Record**.

### Removed

- The **Record what** list, and with it the choice of a monitor by name.
  Move the pointer to the monitor during the countdown instead.

## [0.3.0] - 2026-12-26

### Added

- Screen recording to MP4 (H.264, AAC) of a monitor, a region or the active window, with pause and resume.
  It is tried on one Windows machine and experimental on Linux and macOS.
- Pointer highlight, animated clicks and click sound, with adjustable colours, sizes and transparency.
- Pressed keys drawn on screen, off by default, with a filter and adjustable position, look and size.
- Recording of one or more audio devices, mixed into one track or as one track per device.
- Separate layer mode that keeps effects out of the video until you export it.

### Changed

- macOS 13 or newer is now required.
- The Linux builds of `ferroshot-gui` now need the GStreamer 1.0 and PipeWire libraries to start.
  The `.deb` installs them; for the AppImage and the `.tar.gz` see [Platforms](docs/platforms.md#recording-on-linux).

## [0.2.0] - 2026-12-22

First published release; the `v0.1.0` build failed and was never released.

### Added

- Screen, window and region capture with an annotation editor, undo/redo and crop.
- `ferroshot-gui` desktop app and `ferroshot` console binary for Linux, Windows and macOS.
- Settings window with search, built-in themes and remappable shortcuts.
- Interface in English, German, Spanish, French, Ukrainian, Polish, Chinese and Japanese.
- Application icon.
- Packages: Windows `.msi` and `.zip`, Linux `.AppImage`, `.deb` and `.tar.gz`, macOS `.dmg`.

### Fixed

- The capture button and mode picker stay on one row.
- Annotation edges are smooth in the editor at low zoom.
- Release binaries keep their build stamp.

### Security

- Dependency updates for RustSec advisories and fixes for SonarCloud findings.
{"content_type":"terminal","tokens_before":1471,"tokens_after":1471,"token_count_basis":"o200k_base","ratio":0,"basis":"inferred"}