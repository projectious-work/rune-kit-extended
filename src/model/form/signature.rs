//! A signature as the lines that were drawn (`special-inputs`).

use std::fmt;
use std::fmt::Write as _;

use crate::model::base::ModelError;

/// The most lines of a signature.
pub const SIGNATURE_LINES: usize = 200;
/// The most points of a signature.
pub const SIGNATURE_POINTS: usize = 10_000;
/// Points closer than this share of the width add nothing.
const STEP: f32 = 0.002;

/// The lines of a drawn signature. Its places are shares of the width of the pad: x runs from 0 to
/// 1, y from 0 to the height divided by the width. Its debug output names the counts only.
#[derive(Clone, Default, PartialEq)]
pub struct Signature {
    lines: Vec<Vec<[f32; 2]>>,
}

impl fmt::Debug for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Signature")
            .field("lines", &self.lines.len())
            .field("points", &self.points())
            .finish()
    }
}

impl Signature {
    /// A stored signature.
    ///
    /// # Errors
    ///
    /// `limit_exceeded` with more than [`SIGNATURE_LINES`] or [`SIGNATURE_POINTS`]; `non_finite`
    /// if a place is no number from 0 to 1.
    pub fn from_lines(lines: Vec<Vec<[f32; 2]>>) -> Result<Signature, ModelError> {
        let signature = Signature { lines };
        if signature.lines.len() > SIGNATURE_LINES || signature.points() > SIGNATURE_POINTS {
            let limit = "signature";
            return Err(ModelError::LimitExceeded { limit });
        }
        let mut places = signature.lines.iter().flatten().flatten();
        if let Some(index) = places.position(|v| !(0.0..=1.0).contains(v)) {
            return Err(ModelError::NonFinite { index: index / 2 });
        }
        Ok(signature)
    }

    /// The lines with their points in order.
    pub fn lines(&self) -> &[Vec<[f32; 2]>] {
        &self.lines
    }

    /// Whether nothing was drawn.
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    fn points(&self) -> usize {
        self.lines.iter().map(Vec::len).sum()
    }

    /// Starts a line. `false` if there is no room for one more.
    pub(crate) fn begin(&mut self, at: [f32; 2]) -> bool {
        let room = self.lines.len() < SIGNATURE_LINES && self.points() < SIGNATURE_POINTS;
        if room {
            self.lines.push(vec![inside(at)]);
        }
        room
    }

    /// Draws the last line on. Points without a difference are left out.
    pub(crate) fn go_on(&mut self, at: [f32; 2]) {
        let at = inside(at);
        let full = self.points() >= SIGNATURE_POINTS;
        let Some(line) = self.lines.last_mut() else {
            return;
        };
        let far = |[x, y]: [f32; 2]| (at[0] - x).hypot(at[1] - y) >= STEP;
        if !full && line.last().is_none_or(|last| far(*last)) {
            line.push(at);
        }
    }

    /// Takes the last line back.
    pub fn undo(&mut self) {
        self.lines.pop();
    }

    /// The lines as the path of an SVG picture whose pad is `width` units wide. The host draws it
    /// with a round line of about 0.006 of that width.
    pub fn svg_path(&self, width: f32) -> String {
        let mut out = String::new();
        for line in &self.lines {
            for (at, [x, y]) in line.iter().enumerate() {
                let sign = if at == 0 { 'M' } else { 'L' };
                // Writing into a text cannot fail.
                let _ = write!(out, "{sign}{:.1} {:.1}", x * width, y * width);
            }
            // A dot is a line to the same place.
            if let [[x, y]] = line.as_slice() {
                let _ = write!(out, "L{:.1} {:.1}", x * width, y * width);
            }
        }
        out
    }
}

/// The place inside the pad; one that is no number becomes the corner.
fn inside(at: [f32; 2]) -> [f32; 2] {
    at.map(|v| {
        if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        }
    })
}

#[cfg(test)]
// A test may stop at a value that is not there.
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{SIGNATURE_LINES, SIGNATURE_POINTS, Signature};

    /// `SPI-030`: lines are drawn, thinned out and taken back.
    #[test]
    fn spi030_lines_of_a_signature() {
        let mut signature = Signature::default();
        assert!(signature.begin([0.1, 0.2]));
        signature.go_on([0.1005, 0.2]);
        signature.go_on([0.5, 7.0]);
        assert!(signature.begin([f32::NAN, -1.0]));
        assert_eq!(signature.lines()[0], [[0.1, 0.2], [0.5, 1.0]]);
        assert_eq!(signature.lines()[1], [[0.0, 0.0]]);
        assert_eq!(
            signature.svg_path(100.0),
            "M10.0 20.0L50.0 100.0M0.0 0.0L0.0 0.0"
        );
        assert_eq!(
            format!("{signature:?}"),
            "Signature { lines: 2, points: 3 }"
        );
        signature.undo();
        signature.undo();
        signature.undo();
        assert!(signature.is_empty());
        signature.go_on([0.0, 0.0]);
        assert!(signature.is_empty(), "no line to go on with");
    }

    /// `SPI-031`: neither drawing nor a stored signature passes the limits.
    #[test]
    fn spi031_limits() {
        let mut signature = Signature::default();
        signature.begin([0.0, 0.0]);
        for at in 0..SIGNATURE_POINTS * 2 {
            signature.go_on([(at % 2) as f32, 0.0]);
        }
        assert_eq!(signature.lines()[0].len(), SIGNATURE_POINTS);
        assert!(!signature.begin([0.0, 0.0]));
        let stored = signature.lines().to_vec();
        assert_eq!(Signature::from_lines(stored.clone()), Ok(signature));
        let more = [stored, vec![vec![[0.0, 0.0]]]].concat();
        assert!(Signature::from_lines(more).is_err());
        assert!(Signature::from_lines(vec![Vec::new(); SIGNATURE_LINES + 1]).is_err());
        for bad in [f32::NAN, 1.1, -0.1, f32::INFINITY] {
            assert!(Signature::from_lines(vec![vec![[0.0, bad]]]).is_err());
        }
    }
}
