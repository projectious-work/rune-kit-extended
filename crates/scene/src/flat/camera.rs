//! The camera over a 2D scene.

/// Which part of a 2D scene a view shows: the place in its middle and the points of the screen for
/// one unit of the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera2 {
    /// The place in the middle of the view.
    pub center: [f32; 2],
    /// Points of the screen for one unit of the scene.
    pub zoom: f32,
}

impl Default for Camera2 {
    fn default() -> Camera2 {
        Camera2 {
            center: [0.0; 2],
            zoom: 1.0,
        }
    }
}

impl Camera2 {
    /// The smallest zoom.
    pub const MIN: f32 = 1e-4;
    /// The largest zoom.
    pub const MAX: f32 = 1e4;

    /// The camera that shows the box `bounds` (left, top, right, bottom) in a view of `size` points
    /// with `margin` points around it.
    pub fn fit(bounds: [f32; 4], size: [f32; 2], margin: f32) -> Camera2 {
        let [left, top, right, bottom] = bounds;
        let room = |points: f32| (points - 2.0 * margin).max(1.0);
        let (wide, high) = ((right - left).max(1e-6), (bottom - top).max(1e-6));
        let zoom = (room(size[0]) / wide).min(room(size[1]) / high);
        Camera2 {
            center: [(left + right) / 2.0, (top + bottom) / 2.0],
            zoom: zoom.clamp(Camera2::MIN, Camera2::MAX),
        }
    }

    /// Where a place of the scene is in a view of `size` points.
    pub fn to_view(&self, [x, y]: [f32; 2], size: [f32; 2]) -> [f32; 2] {
        [
            (x - self.center[0]) * self.zoom + size[0] / 2.0,
            (y - self.center[1]) * self.zoom + size[1] / 2.0,
        ]
    }

    /// Which place of the scene is at a point of the view.
    pub fn to_scene(&self, [x, y]: [f32; 2], size: [f32; 2]) -> [f32; 2] {
        [
            (x - size[0] / 2.0) / self.zoom + self.center[0],
            (y - size[1] / 2.0) / self.zoom + self.center[1],
        ]
    }

    /// Moves the look over the scene by points of the screen.
    pub fn pan(&mut self, [x, y]: [f32; 2]) {
        let center = [
            self.center[0] + x / self.zoom,
            self.center[1] + y / self.zoom,
        ];
        if center.iter().all(|n| n.abs() <= crate::MAX_NUMBER) {
            self.center = center;
        }
    }

    /// Zooms by a factor; the place at the point `at` of the view stays there.
    pub fn zoom_at(&mut self, at: [f32; 2], factor: f32, size: [f32; 2]) {
        let zoom = (self.zoom * factor).clamp(Camera2::MIN, Camera2::MAX);
        if !zoom.is_finite() {
            return;
        }
        let before = self.to_scene(at, size);
        self.zoom = zoom;
        let after = self.to_scene(at, size);
        self.center = [
            self.center[0] + before[0] - after[0],
            self.center[1] + before[1] - after[1],
        ];
    }
}

#[cfg(test)]
mod tests {
    use super::Camera2;

    const SIZE: [f32; 2] = [400.0, 200.0];

    fn close(a: [f32; 2], b: [f32; 2]) -> bool {
        (a[0] - b[0]).abs() < 1e-2 && (a[1] - b[1]).abs() < 1e-2
    }

    #[test]
    fn scv010_a_zoom_keeps_the_place_under_the_pointer() {
        let mut camera = Camera2::fit([0.0, 0.0, 100.0, 100.0], SIZE, 0.0);
        assert_eq!(camera.zoom, 2.0);
        let at = [321.0, 45.0];
        let place = camera.to_scene(at, SIZE);
        camera.zoom_at(at, 3.0, SIZE);
        assert_eq!(camera.zoom, 6.0);
        assert!(close(camera.to_view(place, SIZE), at));
        camera.zoom_at(at, f32::NAN, SIZE);
        assert_eq!(camera.zoom, 6.0);
        camera.zoom_at(at, 1e30, SIZE);
        assert_eq!(camera.zoom, Camera2::MAX);
    }

    #[test]
    fn scv010_panning_moves_the_look() {
        let mut camera = Camera2 {
            center: [0.0, 0.0],
            zoom: 2.0,
        };
        camera.pan([20.0, -10.0]);
        assert!(close(camera.center, [10.0, -5.0]));
        camera.pan([f32::INFINITY, 0.0]);
        assert!(close(camera.center, [10.0, -5.0]));
    }
}
