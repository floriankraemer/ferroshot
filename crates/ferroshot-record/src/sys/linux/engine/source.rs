// SPDX-FileCopyrightText: 2026 Florian Krämer
// SPDX-License-Identifier: GPL-3.0-only

//! Where the video frames come from, and how the recorded part maps into them.

use super::area::{Crop, Mapping, crop};
use super::shared::{Geometry, Shared};
use super::{plugins, portal, x11_capture};
use crate::{Point, RecordError, RecordingRequest, Result, Target};
use ferroshot_core::capture::default_backend;
use std::sync::Arc;
use std::thread::JoinHandle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Wayland,
    X11,
}

impl Session {
    pub fn current() -> Option<Self> {
        let present = |name| std::env::var_os(name).filter(|v| !v.is_empty());
        let wayland = present("WAYLAND_DISPLAY").is_some()
            || present("XDG_SESSION_TYPE").is_some_and(|kind| kind == "wayland");
        if wayland {
            return Some(Self::Wayland);
        }
        present("DISPLAY").map(|_| Self::X11)
    }

    pub fn require() -> Result<Self> {
        Self::current()
            .ok_or_else(|| RecordError::Unsupported("there is no X11 or Wayland session".into()))
    }
}

/// The portal can share several monitors, but as streams of their own with the pointer reported in
/// only one of them. Putting those together is untested, so it is refused.
fn refuse_several_monitors(target: Target) -> Result<()> {
    let several = || default_backend().monitor_count().is_some_and(|n| n > 1);
    if target == Target::AllMonitors && several() {
        return Err(RecordError::SeveralMonitors);
    }
    Ok(())
}

pub enum Source {
    X11(x11_capture::Grab),
    Wayland(portal::Cast),
}

impl Source {
    pub fn open(session: Session, request: &RecordingRequest) -> Result<Self> {
        match session {
            Session::X11 => x11_capture::Grab::open(request.target).map(Self::X11),
            Session::Wayland => {
                refuse_several_monitors(request.target)?;
                plugins::require(&["pipewiresrc", "videorate", "videocrop", "videoscale"])?;
                portal::Cast::open(request).map(Self::Wayland)
            }
        }
    }

    /// Whether the renderer has to draw the pointer into the frames.
    pub fn draws_pointer(&self) -> bool {
        match self {
            Self::X11(_) => true,
            Self::Wayland(cast) => cast.pointer_metadata(),
        }
    }

    /// The pipeline fragment from the source element, named `source`, to raw frames.
    pub fn description(&self, fps: u32) -> String {
        match self {
            Self::X11(grab) => grab.description(fps),
            Self::Wayland(cast) => cast.description(fps),
        }
    }

    /// Computes, for frames of the captured size, the crop and the video geometry after it.
    pub fn geometry_fn(
        &self,
    ) -> impl Fn((u32, u32)) -> Result<(Crop, Geometry)> + Send + Sync + use<> {
        // Already cropped by the grab, whose origin is in root window coordinates.
        let grabbed = match self {
            Self::X11(grab) => Some((grab.scale(), grab.zoom(), grab.origin())),
            Self::Wayland(_) => None,
        };
        let mapping = match self {
            Self::X11(_) => Mapping::default(),
            Self::Wayland(cast) => cast.mapping(),
        };
        move |captured| {
            let (crop, scale, zoom, origin) = match grabbed {
                Some((scale, zoom, origin)) => (Crop::default(), scale, zoom, origin),
                None => {
                    let (crop, scale) = crop(captured, mapping.logical, mapping.region)?;
                    let origin = Point {
                        x: crop.left as i32,
                        y: crop.top as i32,
                    };
                    (crop, scale, 1.0, origin)
                }
            };
            let geometry = Geometry {
                width: captured.0 - crop.left - crop.right,
                height: captured.1 - crop.top - crop.bottom,
                scale,
                zoom,
                origin,
            };
            Ok((crop, geometry))
        }
    }

    /// Starts the threads that feed the pipeline and report the pointer.
    pub fn spawn(
        &mut self,
        pipeline: &gstreamer::Pipeline,
        shared: &Arc<Shared>,
    ) -> Result<Vec<JoinHandle<()>>> {
        match self {
            Self::X11(grab) => grab.spawn(pipeline, shared),
            Self::Wayland(cast) => cast.spawn(shared),
        }
    }
}
