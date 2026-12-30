//! The symbols of the parts, each in its own place: to the right along the part, and across it to
//! the left of the way, so that a part that runs to the right has it above.

use super::{DeviceKind, PartKind};
use crate::model::drawing::gates::Norm;
use crate::model::drawing::{Anchor, Paint, Sketch, Stroke, Tip, Tone, Type, Weight, arc, bezier};

/// The radius of sources, meters and lamps.
const ROUND: f32 = 15.0;

/// The pen for one symbol, which stands somewhere and has a direction.
pub(super) struct Symbol<'p, 'a> {
    pub pen: &'p mut Sketch<'a>,
    pub at: [f32; 2],
    /// The direction of the part, one point long.
    pub along: [f32; 2],
    /// The direction that is up in the symbol, one point long.
    pub up: [f32; 2],
    pub tone: Tone,
    pub norm: Norm,
}

impl Symbol<'_, '_> {
    pub fn place(&self, [u, v]: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| self.at[i] + u * self.along[i] + v * self.up[i])
    }

    fn places(&self, points: impl IntoIterator<Item = [f32; 2]>) -> Vec<[f32; 2]> {
        points.into_iter().map(|point| self.place(point)).collect()
    }

    pub fn edge(&self) -> Stroke {
        Stroke::new(self.tone, Weight::Outline)
    }

    /// Plates and bars, which carry the meaning of a symbol.
    fn strong(&self) -> Stroke {
        Stroke::new(self.tone, Weight::Data)
    }

    fn paint(&self) -> Paint {
        match self.tone {
            Tone::Ink => Paint::plain(self.edge()),
            tone => Paint::node(tone),
        }
    }

    pub fn line(&mut self, points: impl IntoIterator<Item = [f32; 2]>) {
        self.stroke(points, self.edge());
    }

    fn stroke(&mut self, points: impl IntoIterator<Item = [f32; 2]>, stroke: Stroke) {
        let points = self.places(points);
        self.pen.line(points, stroke);
    }

    fn arrow(&mut self, from: [f32; 2], to: [f32; 2]) {
        let stroke = Stroke::new(self.tone, Weight::Line).tip(Tip::Arrow);
        self.stroke([from, to], stroke);
    }

    fn shape(&mut self, points: impl IntoIterator<Item = [f32; 2]>) {
        let (points, paint) = (self.places(points), self.paint());
        self.pen.shape(points, paint);
    }

    fn circle(&mut self) {
        let paint = self.paint();
        self.pen.circle(self.at, ROUND, paint);
    }

    fn letter(&mut self, letter: &str) {
        self.circle();
        self.pen
            .text(self.at, Anchor::Middle, letter, Type::Label, self.tone);
    }

    fn cuboid(&mut self, wide: f32, high: f32) {
        let (w, h) = (wide / 2.0, high / 2.0);
        self.shape([[-w, -h], [w, -h], [w, h], [-w, h]]);
    }

    /// Bows from `-half` to `half`, as a coil has them.
    fn coil(&mut self, half: f32, bows: usize) {
        let r = half / bows as f32;
        let bow = |n: usize| {
            let middle = -half + r * (2 * n + 1) as f32;
            // Screen coordinates turn upside down here, because up counts as positive.
            arc([middle, 0.0], [r, r * 1.15], 180.0, 360.0)
        };
        self.line((0..bows).flat_map(bow));
    }

    /// Two arrows for light, from the symbol or to it.
    fn light(&mut self, leaves: bool) {
        for u in [-2.0, 6.0] {
            let (near, far) = ([u, 12.0], [u + 9.0, 25.0]);
            if leaves {
                self.arrow(near, far);
            } else {
                self.arrow(far, near);
            }
        }
    }

    fn plus(&mut self, [u, v]: [f32; 2]) {
        self.line([[u - 3.5, v], [u + 3.5, v]]);
        self.line([[u, v - 3.5], [u, v + 3.5]]);
    }

    fn triangle(&mut self) {
        let h = 10.0;
        self.shape([[-9.0, -h], [9.0, 0.0], [-9.0, h]]);
        self.stroke([[9.0, -h], [9.0, h]], self.edge());
        // The wire goes through, as the norm wants it.
        if self.norm == Norm::Iec {
            self.line([[-9.0, 0.0], [9.0, 0.0]]);
        }
    }

    /// The arrow across an adjustable part.
    pub fn adjustable(&mut self) {
        self.arrow([-15.0, -17.0], [15.0, 17.0]);
    }

    /// Draws a part with two ends without its wires, and returns how far it reaches: along the part
    /// to both sides, up, and down.
    pub fn part(&mut self, kind: PartKind) -> [f32; 3] {
        match kind {
            PartKind::Resistor => return self.resistor(),
            PartKind::Fuse => {
                self.cuboid(36.0, 14.0);
                self.line([[-18.0, 0.0], [18.0, 0.0]]);
                return [18.0, 7.0, 7.0];
            }
            PartKind::Capacitor | PartKind::PolarizedCapacitor => {
                for u in [-4.0, 4.0] {
                    self.stroke([[u, -13.0], [u, 13.0]], self.strong());
                }
                if kind == PartKind::PolarizedCapacitor {
                    self.plus([-11.0, 9.0]);
                }
                return [4.0, 13.0, 13.0];
            }
            PartKind::Inductor => {
                self.coil(20.0, 4);
                return [20.0, 7.0, 2.0];
            }
            PartKind::Crystal => {
                self.cuboid(10.0, 26.0);
                for u in [-10.0, 10.0] {
                    self.stroke([[u, -9.0], [u, 9.0]], self.strong());
                }
                return [10.0, 13.0, 13.0];
            }
            PartKind::Diode | PartKind::Zener | PartKind::Led | PartKind::Photodiode => {
                self.triangle();
                if kind == PartKind::Zener {
                    self.line([[9.0, -10.0], [4.0, -10.0]]);
                }
                let light = matches!(kind, PartKind::Led | PartKind::Photodiode);
                if light {
                    self.light(kind == PartKind::Led);
                }
                return [9.0, if light { 26.0 } else { 10.0 }, 10.0];
            }
            PartKind::Battery => {
                for (u, h) in [(-9.0, 13.0), (-3.0, 7.0), (3.0, 13.0), (9.0, 7.0)] {
                    let stroke = if h > 10.0 { self.edge() } else { self.strong() };
                    self.stroke([[u, -h], [u, h]], stroke);
                }
                self.plus([-16.0, 9.0]);
                return [9.0, 13.0, 13.0];
            }
            PartKind::OpenSwitch | PartKind::ClosedSwitch | PartKind::PushButton => {
                return self.switch(kind);
            }
            PartKind::Motor => self.letter("M"),
            PartKind::Generator => self.letter("G"),
            PartKind::Voltmeter => self.letter("V"),
            PartKind::Ammeter => self.letter("A"),
            PartKind::Ohmmeter => self.letter("Ω"),
            PartKind::Lamp => {
                self.circle();
                let r = ROUND * std::f32::consts::FRAC_1_SQRT_2;
                self.line([[-r, -r], [r, r]]);
                self.line([[-r, r], [r, -r]]);
            }
            PartKind::VoltageSource | PartKind::CurrentSource | PartKind::AcSource => {
                self.source(kind);
            }
        }
        [ROUND; 3]
    }

    fn resistor(&mut self) -> [f32; 3] {
        if self.norm == Norm::Iec {
            self.cuboid(40.0, 15.0);
            return [20.0, 7.5, 7.5];
        }
        let peaks = (0..6).map(|n| {
            let side = if n % 2 == 0 { 8.0 } else { -8.0 };
            [-20.0 + 40.0 * (2 * n + 1) as f32 / 12.0, side]
        });
        let whole = std::iter::once([-20.0, 0.0]).chain(peaks);
        self.line(whole.chain([[20.0, 0.0]]));
        [20.0, 8.0, 8.0]
    }

    fn source(&mut self, kind: PartKind) {
        self.circle();
        match (kind, self.norm) {
            (PartKind::AcSource, _) => {
                // The wave stands upright however the part runs.
                let [x, y] = self.at;
                let wave = |s: f32| {
                    bezier(
                        [x, y],
                        [x + s * 3.0, y - s * 9.0],
                        [x + s * 6.0, y - s * 9.0],
                        [x + s * 9.0, y],
                    )
                };
                let mut points = wave(-1.0);
                points.reverse();
                points.extend(wave(1.0));
                let edge = self.edge();
                self.pen.line(points, edge);
            }
            (PartKind::VoltageSource, Norm::Iec) => self.line([[-ROUND, 0.0], [ROUND, 0.0]]),
            (PartKind::VoltageSource, Norm::Us) => {
                self.plus([-7.0, 0.0]);
                self.line([[7.0, -3.5], [7.0, 3.5]]);
            }
            (_, Norm::Iec) => self.line([[0.0, -ROUND], [0.0, ROUND]]),
            (_, Norm::Us) => self.arrow([-10.0, 0.0], [11.0, 0.0]),
        }
    }

    fn switch(&mut self, kind: PartKind) -> [f32; 3] {
        if kind == PartKind::ClosedSwitch {
            self.line([[-14.0, 0.0], [17.0, 7.0]]);
            self.line([[14.0, 0.0], [14.0, 10.0]]);
            return [14.0, 11.0, 2.0];
        }
        self.line([[-14.0, 0.0], [12.0, 13.0]]);
        if kind == PartKind::OpenSwitch {
            return [14.0, 14.0, 2.0];
        }
        let dashed = Stroke::new(self.tone, Weight::Line).dash(crate::model::drawing::Dash::Dashed);
        self.stroke([[-1.0, 7.0], [-1.0, 19.0]], dashed);
        self.line([[-7.0, 16.0], [-7.0, 20.0], [5.0, 20.0], [5.0, 16.0]]);
        [14.0, 21.0, 2.0]
    }

    /// Draws a part that stands at one point, with its wires as far as its terminals.
    pub fn device(&mut self, kind: DeviceKind) {
        match kind {
            DeviceKind::Ground => {
                self.line([[0.0, 0.0], [0.0, -10.0]]);
                for (n, half) in [11.0, 7.0, 3.0].into_iter().enumerate() {
                    let v = -10.0 - 5.0 * n as f32;
                    self.line([[-half, v], [half, v]]);
                }
            }
            DeviceKind::Supply => {
                self.line([[0.0, 0.0], [0.0, 12.0]]);
                self.line([[-9.0, 12.0], [9.0, 12.0]]);
            }
            DeviceKind::Terminal => {
                let paint = Paint::plain(self.edge());
                self.pen.circle(self.at, 3.5, paint);
            }
            DeviceKind::Npn | DeviceKind::Pnp => {
                self.line([[-24.0, 0.0], [-10.0, 0.0]]);
                self.stroke([[-10.0, -12.0], [-10.0, 12.0]], self.strong());
                for side in [-1.0, 1.0] {
                    self.line([[-10.0, side * 5.0], [0.0, side * 13.0], [0.0, side * 24.0]]);
                }
                if kind == DeviceKind::Npn {
                    self.arrow([-10.0, -5.0], [0.0, -13.0]);
                } else {
                    self.arrow([0.0, 13.0], [-10.0, 5.0]);
                }
            }
            DeviceKind::Nmos | DeviceKind::Pmos => {
                self.line([[-24.0, 0.0], [-15.0, 0.0]]);
                self.stroke([[-15.0, -9.0], [-15.0, 9.0]], self.edge());
                self.stroke([[-10.0, -12.0], [-10.0, 12.0]], self.strong());
                for side in [-1.0, 1.0] {
                    self.line([[-10.0, side * 9.0], [0.0, side * 9.0], [0.0, side * 24.0]]);
                }
                if kind == DeviceKind::Nmos {
                    self.arrow([-9.0, -9.0], [1.0, -9.0]);
                } else {
                    self.arrow([0.0, 9.0], [-9.0, 9.0]);
                }
            }
            DeviceKind::OpAmp => {
                self.shape([[-34.0, -40.0], [36.0, 0.0], [-34.0, 40.0]]);
                self.line([[36.0, 0.0], [48.0, 0.0]]);
                for v in [-24.0, 24.0] {
                    self.line([[-48.0, v], [-34.0, v]]);
                }
                self.line([[-28.5, 24.0], [-21.5, 24.0]]);
                self.plus([-25.0, -24.0]);
            }
            DeviceKind::Transformer => self.transformer(),
        }
    }

    fn transformer(&mut self) {
        for side in [-1.0, 1.0] {
            let bows = (0..4).flat_map(|n| {
                let middle = 15.0 - 10.0 * n as f32;
                let half = arc([0.0, middle], [6.0, 5.0], 270.0, 90.0);
                half.into_iter().map(move |[u, v]| [side * (12.0 + u), v])
            });
            let mut coil: Vec<[f32; 2]> = vec![[side * 24.0, 24.0], [side * 12.0, 24.0]];
            coil.extend(bows);
            coil.extend([[side * 12.0, -24.0], [side * 24.0, -24.0]]);
            self.line(coil);
            self.line([[side * 2.0, -20.0], [side * 2.0, 20.0]]);
        }
    }
}
