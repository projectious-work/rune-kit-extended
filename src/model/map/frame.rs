//! What part of the map a view shows: its middle and how far it is zoomed in.

/// How far a user can zoom in.
pub(crate) const MOST_ZOOM: f64 = 32.0;

/// A rectangle `[left, top, right, bottom]` on the map.
pub(super) type Rect = [f64; 4];

/// The part of the map that a view shows, for the host to keep and set again.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MapViewport {
    /// Longitude and latitude of the middle, in degrees.
    pub center: [f64; 2],
    /// How far it is zoomed in: 1 shows the whole extent, 32 is the most.
    pub zoom: f64,
}

/// The middle in units of the map, and the zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    pub(crate) center: [f64; 2],
    pub(crate) zoom: f64,
}

/// A camera over a map in a view of a size in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    pub(crate) size: [f32; 2],
    pub(crate) camera: Camera,
    /// What zoom 1 shows, and how far the middle can move.
    pub(super) home: Rect,
    pub(super) reach: Rect,
}

fn middle(rect: Rect, axis: usize) -> f64 {
    f64::midpoint(rect[axis], rect[axis + 2])
}

impl Frame {
    pub(super) fn new(home: Rect, reach: Rect) -> Frame {
        Frame {
            size: [0.0, 0.0],
            camera: Camera {
                center: [middle(home, 0), middle(home, 1)],
                zoom: 1.0,
            },
            home,
            reach,
        }
    }

    /// The most that the map can be zoomed in.
    #[allow(clippy::unused_self)] // Of this frame, so that an extent can get its own limit.
    pub(crate) fn most(&self) -> f64 {
        MOST_ZOOM
    }

    /// Points for one unit of the map.
    pub(crate) fn scale(&self) -> f64 {
        let fit = |axis: usize| {
            f64::from(self.size[axis]) / (self.home[axis + 2] - self.home[axis]).max(1e-9)
        };
        fit(0).min(fit(1)).max(0.0) * self.camera.zoom
    }

    pub(crate) fn to_view(&self, at: [f32; 2]) -> [f32; 2] {
        let scale = self.scale();
        [0, 1].map(|i| {
            let from_middle = (f64::from(at[i]) - self.camera.center[i]) * scale;
            (from_middle + f64::from(self.size[i]) / 2.0) as f32
        })
    }

    pub(crate) fn to_map(&self, at: [f32; 2]) -> [f64; 2] {
        let scale = self.scale().max(1e-12);
        [0, 1].map(|i| {
            (f64::from(at[i]) - f64::from(self.size[i]) / 2.0) / scale + self.camera.center[i]
        })
    }

    /// Takes this camera as far as the map allows it. Whether anything changed.
    pub(crate) fn look(&mut self, camera: Camera) -> bool {
        let before = self.camera;
        if !camera.zoom.is_finite() || camera.center.iter().any(|v| !v.is_finite()) {
            return false;
        }
        self.camera.zoom = camera.zoom.clamp(1.0, MOST_ZOOM);
        let scale = self.scale().max(1e-12);
        self.camera.center = [0, 1].map(|i| {
            let half = f64::from(self.size[i]) / scale / 2.0;
            let (low, high) = (self.reach[i] + half, self.reach[i + 2] - half);
            let home = middle(self.home, i);
            // A map no larger than the view stays in its middle, whatever rounding adds.
            if low > high - 1e-6 {
                home
            } else {
                camera.center[i].clamp(low.min(home), high.max(home))
            }
        });
        self.camera != before
    }

    /// Zooms and keeps what is at this place of the view where it is.
    pub(crate) fn zoom_at(&mut self, at: [f32; 2], factor: f64) -> bool {
        let held = self.to_map(at);
        let zoom = (self.camera.zoom * factor).clamp(1.0, MOST_ZOOM);
        let kept = self.camera.zoom / zoom;
        let center = [0, 1].map(|i| held[i] + (self.camera.center[i] - held[i]) * kept);
        self.look(Camera { center, zoom })
    }

    /// Moves the map by a distance in points.
    pub(crate) fn pan(&mut self, dx: f32, dy: f32) -> bool {
        let scale = self.scale().max(1e-12);
        let [x, y] = self.camera.center;
        let center = [x - f64::from(dx) / scale, y - f64::from(dy) / scale];
        let zoom = self.camera.zoom;
        self.look(Camera { center, zoom })
    }

    /// Whether the map shows its whole extent as at first.
    pub(crate) fn is_home(&self) -> bool {
        self.camera == Frame::new(self.home, self.reach).camera
    }

    pub(crate) fn go_home(&mut self) -> bool {
        self.look(Frame::new(self.home, self.reach).camera)
    }

    pub(crate) fn resize(&mut self, size: [f32; 2]) {
        self.size = size;
        self.look(self.camera);
    }

    /// Moves so that a place of the map is at least `room` points inside the view.
    pub(crate) fn reveal(&mut self, at: [f32; 2], room: f32) -> bool {
        let shown = self.to_view(at);
        let by = [0, 1].map(|i| {
            let room = room.min(self.size[i] / 2.0);
            shown[i].clamp(room, self.size[i] - room) - shown[i]
        });
        by != [0.0, 0.0] && self.pan(by[0], by[1])
    }
}
