// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Record an X server for a few seconds and export the result. They capture whatever `DISPLAY`
//! shows and change its monitors, so they are ignored and need `FERROSHOT_E2E=1`; run them under
//! `xvfb-run` only. Need `xdotool`, `xrandr` and `xsetroot`.

use super::{export, plugins, recording};
use crate::project::{Entry, Project};
use crate::{
    ExportRequest, InputEvent, InputKind, RecorderEvent, Recording as _, RecordingRequest,
    RecordingSettings, Rect, Target,
};
use ferroshot_core::settings::recording::{AudioSource, EffectsMode, KeyFilter};
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app::AppSink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread;
use std::time::Duration;
use x11rb::connection::Connection as _;

/// The tests share one screen and one pointer.
static SCREEN: Mutex<()> = Mutex::new(());

/// Decodes a stream of a finished file into the sink named `out`.
fn decode(path: &Path, branch: &str) -> Vec<gst::Sample> {
    let pipeline = plugins::parse(&format!(
        "filesrc name=in ! qtdemux name=demux {branch} ! appsink name=out sync=false"
    ))
    .unwrap();
    let file = plugins::element(&pipeline, "in").unwrap();
    file.set_property("location", path);
    let sink = plugins::element(&pipeline, "out").unwrap();
    let sink = sink.downcast::<AppSink>().unwrap();
    pipeline.set_state(gst::State::Playing).unwrap();
    let samples = std::iter::from_fn(|| sink.pull_sample().ok()).collect();
    pipeline.set_state(gst::State::Null).unwrap();
    samples
}

const VIDEO: &str = "demux.video_0 ! h264parse ! avdec_h264";
const AUDIO: &str = "demux.audio_0 ! aacparse ! avdec_aac";

fn decoded_frames(path: &Path) -> u64 {
    decode(path, VIDEO).len() as u64
}

/// When a track of the file ends, in seconds.
fn track_end(path: &Path, branch: &str) -> f64 {
    let last = decode(path, branch).pop().unwrap();
    let buffer = last.buffer().unwrap();
    let end = buffer.pts().unwrap() + buffer.duration().unwrap();
    end.nseconds() as f64 / 1e9
}

/// The brightness of the top left corner in the last frame. The screen is black, and what a decoder
/// cannot decode is grey.
fn last_corner(path: &Path) -> u8 {
    let frames = decode(path, VIDEO);
    let buffer = frames.last().unwrap().buffer().unwrap();
    buffer.map_readable().unwrap()[0]
}

/// When the click sound starts, in seconds.
fn first_sound(path: &Path) -> f64 {
    let branch = "demux.audio_0 ! aacparse ! avdec_aac ! audioconvert \
                  ! audio/x-raw,format=F32LE,channels=1,layout=interleaved";
    let mut before = 0;
    for sample in decode(path, branch) {
        let data = sample.buffer().unwrap().map_readable().unwrap();
        let words = data.as_chunks::<4>().0;
        let loud = |bytes: &[u8; 4]| f32::from_le_bytes(*bytes).abs() > 0.02;
        if let Some(index) = words.iter().position(loud) {
            return (before + index) as f64 / 48_000.0;
        }
        before += words.len();
    }
    panic!("the click is not in the audio");
}

/// When the mouse button went down, as the project file has it.
fn first_click(project: &Path) -> f64 {
    let entries = Project::read(project).unwrap().entries;
    let click = entries.iter().find_map(|entry| match entry {
        Entry::Input(InputEvent {
            at,
            kind: InputKind::Button { pressed: true, .. },
        }) => Some(at.as_secs_f64()),
        _ => None,
    });
    click.unwrap()
}

fn pause(millis: u64) {
    thread::sleep(Duration::from_millis(millis));
}

fn tool(name: &str, args: &[&str]) {
    let status = Command::new(name).args(args).status().unwrap();
    assert!(status.success(), "{name} {args:?}");
    pause(150);
}

fn xdotool(args: &[&str]) {
    tool("xdotool", args);
}

fn output_dir() -> PathBuf {
    std::env::var_os("FERROSHOT_E2E_DIR").map_or_else(std::env::temp_dir, Into::into)
}

fn record(output: &Path, settings: RecordingSettings) -> crate::Summary {
    let (events, received) = mpsc::channel();
    let request = RecordingRequest {
        target: Target::Region(Rect::new(0, 0, 640, 360)),
        output: output.into(),
        settings,
        include_pointer: true,
    };
    let mut running = recording::start(request, events).unwrap();
    pause(500);
    xdotool(&["mousemove", "100", "100"]);
    xdotool(&["click", "1"]);
    xdotool(&["key", "ctrl+s"]);
    xdotool(&["mousemove", "300", "200"]);
    running.pause();
    pause(1000);
    running.resume();
    // Long enough for a second keyframe interval.
    pause(2800);
    let summary = Box::new(running).stop().unwrap();
    for event in received.try_iter() {
        println!("event: {event:?}");
        assert!(!matches!(event, RecorderEvent::Failed(_)));
    }
    summary
}

#[test]
#[ignore = "captures the X display; see the module comment"]
fn records_and_exports_an_x_display() {
    if std::env::var_os("FERROSHOT_E2E").is_none() {
        return;
    }
    let _screen = SCREEN.lock().unwrap_or_else(PoisonError::into_inner);
    // Xvfb resets itself whenever its last client leaves.
    let _connection = x11rb::connect(None).unwrap();
    let dir = output_dir();
    println!("capabilities: {:?}", super::capabilities());
    println!("devices: {:?}", super::audio_devices());
    let mut settings = RecordingSettings::default();
    settings.keys.show = true;
    settings.keys.filter = KeyFilter::ShortcutsOnly;
    settings.keys.display_ms = 5000;
    settings.cursor.click_sound = true;
    if let Ok(devices) = super::audio_devices() {
        settings.audio.devices = devices
            .into_iter()
            .take(1)
            .map(|d| AudioSource {
                id: d.id,
                volume: 100,
            })
            .collect();
    }

    let burned = record(&dir.join("burned.mp4"), settings.clone());
    println!("burned: {burned:?}");
    // The ripple alone takes 0.4 s, which is 24 frames, or half of that on a busy machine.
    assert!(burned.frames > 12, "the ripple and the keys move");
    assert_eq!(decoded_frames(&burned.path), burned.frames);
    assert!(last_corner(&burned.path) < 32);
    assert!(
        burned.duration < Duration::from_secs(5),
        "the pause is cut out"
    );

    settings.effects_mode = EffectsMode::SeparateLayer;
    let layered = record(&dir.join("layered.mp4"), settings.clone());
    println!("layered: {layered:?}");
    assert_eq!(decoded_frames(&layered.path), layered.frames);
    assert!(last_corner(&layered.path) < 32);
    let project = layered.project.clone().unwrap();
    let late = first_sound(&layered.path) - first_click(&project);
    assert!(late.abs() < 0.01, "the click sound is {late} s late");
    // The export copies the audio unchanged and draws video for as long as the longer track,
    // which is the audio when its last block ends after the last frame.
    let length = track_end(&layered.path, VIDEO).max(track_end(&layered.path, AUDIO));
    let request = ExportRequest {
        video: layered.path,
        project: layered.project.unwrap(),
        output: dir.join("exported.mp4"),
        settings,
    };
    let (events, received) = mpsc::channel();
    export::run(&request, &events).unwrap();
    assert!(
        received
            .try_iter()
            .any(|e| e == RecorderEvent::ExportProgress(1.0))
    );
    let expected = length * f64::from(request.settings.fps);
    let exported = decoded_frames(&request.output) as f64;
    println!("exported: {exported} of {expected} frames");
    assert!((exported - expected).abs() <= 1.0);
    assert!(last_corner(&request.output) < 32);
    let late = first_sound(&request.output) - first_click(&request.project);
    assert!(late.abs() < 0.01, "the exported click is {late} s late");
}

/// The brightness of the last frame around a point.
fn brightness(frame: &gst::Sample, (x, y): (u32, u32)) -> u32 {
    let shape = frame.caps().unwrap().structure(0).unwrap();
    let stride = (shape.get::<i32>("width").unwrap() as usize).next_multiple_of(4);
    let picture = frame.buffer().unwrap().map_readable().unwrap();
    let row = |dy: usize| {
        let start = (y as usize - 4 + dy) * stride + x as usize - 4;
        picture[start..start + 8].iter().map(|v| u32::from(*v))
    };
    (0..8).flat_map(row).sum::<u32>() / 64
}

/// The left monitor is as high as the screen, the right one covers its lower two thirds.
#[test]
#[ignore = "captures the X display; see the module comment"]
fn records_all_monitors_of_an_x_display() {
    if std::env::var_os("FERROSHOT_E2E").is_none() {
        return;
    }
    let _screen = SCREEN.lock().unwrap_or_else(PoisonError::into_inner);
    let (connection, number) = x11rb::connect(None).unwrap();
    let root = &connection.setup().roots[number];
    let (width, height) = (root.width_in_pixels, root.height_in_pixels);
    let (half, third) = (width / 2, height / 3);
    let left = format!("{half}/300x{height}/200+0+0");
    let right = format!("{half}/300x{}/200+{half}+{third}", height - third);
    tool("xrandr", &["--setmonitor", "left", &left, "screen"]);
    tool("xrandr", &["--setmonitor", "right", &right, "none"]);
    tool("xsetroot", &["-solid", "white"]);
    let pointer = (u32::from(half + half / 2), u32::from(height - third));
    xdotool(&["mousemove", &pointer.0.to_string(), &pointer.1.to_string()]);

    let output = output_dir().join("all-monitors.mp4");
    let mut settings = RecordingSettings::default();
    settings.cursor.highlight = true;
    let request = RecordingRequest {
        target: Target::AllMonitors,
        output: output.clone(),
        settings,
        include_pointer: true,
    };
    let running = recording::start(request, mpsc::channel().0).unwrap();
    pause(1500);
    let summary = Box::new(running).stop().unwrap();
    println!("all monitors: {summary:?}");
    tool("xsetroot", &["-solid", "black"]);
    tool("xrandr", &["--delmonitor", "left"]);
    tool("xrandr", &["--delmonitor", "right"]);

    let gray = "demux.video_0 ! h264parse ! avdec_h264 ! videoconvert ! video/x-raw,format=GRAY8";
    let frames = decode(&output, gray);
    let frame = frames.last().unwrap();
    let (w, h, zoom) = crate::desktop::encodable(width.into(), height.into());
    let shape = frame.caps().unwrap().structure(0).unwrap();
    assert_eq!(shape.get::<i32>("width"), Ok(w as i32));
    assert_eq!(shape.get::<i32>("height"), Ok(h as i32));
    let at = |(x, y): (u32, u32)| {
        let place = |v: u32| (v as f32 * zoom) as u32;
        brightness(frame, (place(x), place(y)))
    };
    let mirrored = (u32::from(half / 2), pointer.1);
    assert!(at(mirrored) > 240, "the left monitor is white");
    assert!(
        at((pointer.0, u32::from(third) + 40)) > 240,
        "so is the right one"
    );
    assert!(
        at((pointer.0, u32::from(third) / 2)) < 16,
        "the gap is black"
    );
    assert!(at(pointer) < 240, "the pointer is where it was put");
}
