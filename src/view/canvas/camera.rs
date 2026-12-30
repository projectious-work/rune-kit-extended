//! Which part of the drawing shows, and how large.

/// The least and the greatest scale.
pub(super) const SCALES: [f32; 2] = [0.05, 20.0];

/// How a drawing is looked at: the point of it in the left top corner of the view, and the scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Camera {
    pub(super) at: [f32; 2],
    pub(super) scale: f32,
}

impl Camera {
    /// The whole box `[left, top, width, height]` in the middle of a view, never larger than life. An
    /// empty box stands for the origin.
    pub(super) fn around([x, y, w, h]: [f32; 4], view: [f32; 2], pad: f32) -> Camera {
        let room = view.map(|side| (side - 2.0 * pad).max(1.0));
        let scale = (room[0] / w.max(1.0)).min(room[1] / h.max(1.0));
        let scale = scale.clamp(SCALES[0], 1.0);
        Camera {
            at: [
                x + w / 2.0 - view[0] / scale / 2.0,
                y + h / 2.0 - view[1] / scale / 2.0,
            ],
            scale,
        }
    }

    /// Where a point of the drawing is in the view.
    pub(super) fn place(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| (at[i] - self.at[i]) * self.scale)
    }

    /// Which point of the drawing is there in the view.
    pub(super) fn point(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| at[i] / self.scale + self.at[i])
    }

    /// Moves the drawing in the view.
    pub(super) fn pan(&mut self, by: [f32; 2]) {
        for (at, by) in self.at.iter_mut().zip(by) {
            *at -= by / self.scale;
        }
    }

    /// Changes the scale, while the point of the drawing at `there` in the view stays.
    pub(super) fn zoom(&mut self, factor: f32, there: [f32; 2]) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let held = self.point(there);
        self.scale = (self.scale * factor).clamp(SCALES[0], SCALES[1]);
        self.at = [0, 1].map(|i| held[i] - there[i] / self.scale);
    }

    /// The box of the drawing that a view of this size shows.
    pub(super) fn shown(&self, view: [f32; 2]) -> [f32; 4] {
        [
            self.at[0],
            self.at[1],
            view[0] / self.scale,
            view[1] / self.scale,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::Camera;

    fn near(a: [f32; 2], b: [f32; 2]) -> bool {
        (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01
    }

    #[test]
    fn cnv020_the_point_under_the_pointer_stays_while_the_scale_changes() {
        let mut camera = Camera {
            at: [-30.0, 12.0],
            scale: 0.8,
        };
        let there = [140.0, 90.0];
        let point = camera.point(there);
        for factor in [1.4, 0.3, 90.0, 0.000_1] {
            camera.zoom(factor, there);
            assert!(near(camera.point(there), point), "{camera:?}");
            assert!(near(camera.place(point), there), "{camera:?}");
        }
        assert_eq!(camera.scale, 0.05);
        camera.zoom(f32::NAN, there);
        assert_eq!(camera.scale, 0.05);
    }

    #[test]
    fn cnv021_the_first_look_shows_all_and_is_never_larger_than_life() {
        let camera = Camera::around([100.0, 50.0, 1_000.0, 200.0], [500.0, 400.0], 50.0);
        assert!((camera.scale - 0.4).abs() < 0.001);
        assert!(near(camera.place([600.0, 150.0]), [250.0, 200.0]));
        let small = Camera::around([0.0, 0.0, 10.0, 10.0], [500.0, 400.0], 50.0);
        assert_eq!(small.scale, 1.0);
        let empty = Camera::around([0.0; 4], [500.0, 400.0], 50.0);
        assert!(near(empty.place([0.0, 0.0]), [250.0, 200.0]));
    }
}
