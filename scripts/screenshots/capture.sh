#!/usr/bin/env bash
# Runs inside the Linux builder image (see `make screenshots`): drives ferroshot-gui on a
# virtual X server and writes the screenshots of the manual. Coordinates are for the dark theme
# at these window sizes; a layout change means updating them.
set -euo pipefail
cd "$(dirname "$0")/../.."

out=docs/assets/screenshots
export HOME
HOME=/tmp/demo
rm -rf "$HOME"
export DISPLAY=:99
settings=$HOME/.config/ferroshot/settings.toml
app_pid=

pause() { sleep "${1:-0.3}"; }
move() { xdotool mousemove "$1" "$2"; pause; }
click() { move "$1" "$2"; xdotool click 1; pause; }
key() { xdotool key "$1"; pause; }

drag() {
    move "$1" "$2"
    xdotool mousedown 1
    pause
    move $((($1 + $3) / 2)) $((($2 + $4) / 2))
    move "$3" "$4"
    xdotool mouseup 1
    pause
}

window() { xdotool search --sync --onlyvisible --name "^$1\$" | head -1; }

# There is no window manager, so a window that was hidden has to be focused again.
focus() {
    xdotool windowfocus "$(window "$1")"
    pause 0.5
}

shoot() {
    pause 1
    import -window "${2:-root}" -strip +dither -colors 256 "PNG8:$out/$1.png"
}

start_app() {
    "${CARGO_TARGET_DIR:-target}/release/ferroshot-gui" >"$HOME/app.log" 2>&1 &
    app_pid=$!
    xdotool windowsize "$(window Ferroshot)" 1280 720
    pause 2
    focus Ferroshot
}

stop_app() {
    kill "$app_pid"
    wait "$app_pid" || true
}

launcher_and_editor() {
    move 640 650
    shoot launcher
    key ctrl+1
    pause 3
    focus Ferroshot
    annotate
    move 640 685
    shoot editor
    click 1005 691 # Discard
}

annotate() {
    key h
    click 230 83 # yellow
    drag 418 445 541 445
    key r
    click 174 83 # red
    drag 349 425 1111 465
    key a
    drag 995 590 1062 466
    key x
    drag 357 596 592 619
    key m
    click 349 425
    click 1018 180
    key t
    click 860 588
    xdotool type --delay 40 'Retry this one'
    key Return
    key v
    key Escape
}

region_overlay() {
    focus Ferroshot
    key ctrl+5
    pause 3
    drag 192 244 1262 589
    move 18 540
    shoot region-overlay
    click 236 615 # Cancel
    pause 2
}

# $1 is the y position of the tab, $2 the name of the screenshot.
settings_tab() {
    click 79 "$1"
    move 120 450
    shoot "$2" "$(window Settings)"
}

settings_window() {
    focus Ferroshot
    click 1252 29 # gear
    focus Settings
    settings_tab 177 settings-recording
    settings_tab 211 settings-effects
}

recording_and_export() {
    click 171 29 # Recording
    click 230 408 # Full screen
    pause 8
    move 640 650
    shoot main-recording
    focus Ferroshot
    click 1229 28 # Stop
    pause 3
    move 300 560
    shoot export-recording "$(window 'Export recording')"
}

mkdir -p "$HOME/Videos" "$(dirname "$settings")"
echo 'XDG_VIDEOS_DIR="$HOME/Videos"' >"$HOME/.config/user-dirs.dirs"
Xvfb "$DISPLAY" -screen 0 1280x720x24 -nolisten tcp 2>/dev/null &
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT
pause 2
# display exits with 1 after painting the root window.
display -window root scripts/screenshots/demo-page.png || true

start_app
launcher_and_editor
region_overlay
settings_window
stop_app

printf '[recording]\neffects_mode = "separate_layer"\n[recording.keys]\nshow = true\n' >"$settings"
start_app
recording_and_export
stop_app
