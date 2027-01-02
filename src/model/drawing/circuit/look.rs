//! How a circuit diagram looks: symbols, wires, joints and the texts beside them.

use super::symbols::Symbol;
use super::{Circuit, CircuitPart, DeviceKind, GridPoint, PartKind, Stand, turned};
use crate::model::drawing::over::{listed, said, spoken, width, write};
use crate::model::drawing::{Anchor, Area, Picture, Sketch, Stroke, Tip, Tone, Type, Weight};

/// The length of a step of the grid.
const STEP: f32 = 24.0;

fn place(point: GridPoint) -> [f32; 2] {
    point.map(|steps| steps as f32 * STEP)
}

fn part_word(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Resistor => "Resistor",
        PartKind::Fuse => "Fuse",
        PartKind::Capacitor => "Capacitor",
        PartKind::PolarizedCapacitor => "Polarized capacitor",
        PartKind::Inductor => "Inductor",
        PartKind::Crystal => "Crystal",
        PartKind::Diode => "Diode",
        PartKind::Zener => "Zener diode",
        PartKind::Led => "Light-emitting diode",
        PartKind::Photodiode => "Photodiode",
        PartKind::VoltageSource => "Voltage source",
        PartKind::CurrentSource => "Current source",
        PartKind::AcSource => "AC source",
        PartKind::Battery => "Battery",
        PartKind::Lamp => "Lamp",
        PartKind::Motor => "Motor",
        PartKind::Generator => "Generator",
        PartKind::Voltmeter => "Voltmeter",
        PartKind::Ammeter => "Ammeter",
        PartKind::Ohmmeter => "Ohmmeter",
        PartKind::OpenSwitch => "Open switch",
        PartKind::ClosedSwitch => "Closed switch",
        PartKind::PushButton => "Push button",
    }
}

fn device_word(kind: DeviceKind) -> &'static str {
    match kind {
        DeviceKind::Ground => "Ground",
        DeviceKind::Supply => "Supply",
        DeviceKind::Terminal => "Terminal",
        DeviceKind::Npn => "NPN transistor",
        DeviceKind::Pnp => "PNP transistor",
        DeviceKind::Nmos => "N-channel MOSFET",
        DeviceKind::Pmos => "P-channel MOSFET",
        DeviceKind::OpAmp => "Operational amplifier",
        DeviceKind::Transformer => "Transformer",
    }
}

/// The box around two others.
fn around(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [x, y] = [a[0].min(b[0]), a[1].min(b[1])];
    let far = |i: usize| (a[i] + a[i + 2]).max(b[i] + b[i + 2]);
    [x, y, far(0) - x, far(1) - y]
}

/// Texts beside a point: on one line above, below or on a slant, and below each other at a side.
fn notes(pen: &mut Sketch<'_>, at: [f32; 2], side: [f32; 2], texts: [&str; 2], tone: Tone) {
    let anchor = Anchor::toward(side);
    let there: Vec<&str> = texts.into_iter().filter(|text| !text.is_empty()).collect();
    let style = Type::Label;
    match there[..] {
        [name, value] if matches!(anchor, Anchor::Left | Anchor::Right) => {
            let line = pen.measure(name, style)[1];
            for (text, away) in [(name, -0.5), (value, 0.5)] {
                write(pen, [at[0], at[1] + away * line], anchor, text, style, tone);
            }
        }
        [name, value] => {
            let gap = pen.spacing().related;
            let [first, second] = [name, value].map(|text| width(pen, text, style));
            let whole = first + gap + second;
            // Where a single text of this width would begin.
            let start = match anchor {
                Anchor::Above | Anchor::Below => at[0] - whole / 2.0,
                Anchor::AboveLeft | Anchor::BelowLeft => at[0] - whole,
                _ => at[0],
            };
            let up = matches!(
                anchor,
                Anchor::Above | Anchor::AboveLeft | Anchor::AboveRight
            );
            let row = if up { Anchor::Above } else { Anchor::Below };
            write(pen, [start + first / 2.0, at[1]], row, name, style, tone);
            let second = start + first + gap + second / 2.0;
            write(pen, [second, at[1]], row, value, style, tone);
        }
        [text] => {
            write(pen, at, anchor, text, style, tone);
        }
        _ => {}
    }
}

impl CircuitPart {
    /// Draws a part with two ends and its texts, and returns where it is hit.
    fn draw_between(&self, symbol: &mut Symbol<'_, '_>, kind: PartKind, long: f32) -> Area {
        let [half, mut above, mut below] = symbol.part(kind);
        if self.adjustable {
            symbol.adjustable();
            (above, below) = (above.max(17.0), below.max(17.0));
        }
        let lead = long / 2.0;
        if half < lead {
            symbol.line([[-lead, 0.0], [-half, 0.0]]);
            symbol.line([[half, 0.0], [lead, 0.0]]);
        }
        let tone = self.tone;
        let up = symbol.up;
        let down = up.map(|v| -v);
        // Texts stand above a part that runs to the side and to the right of one that runs up or
        // down, whatever its direction; the arrow of the voltage takes the other side.
        let first = if up[1].abs() > 0.5 {
            up[1] < 0.0
        } else {
            up[0] > 0.0
        };
        let first = first != self.flipped;
        let (side, away, other, far) = if first {
            (up, above, down, -below)
        } else {
            (down, -below, up, above)
        };
        let mut far = far;
        if !self.voltage.is_empty() {
            far += 8.0_f32.copysign(far);
            let stroke = Stroke::new(tone, Weight::Line).tip(Tip::Arrow);
            let arrow = [symbol.place([-20.0, far]), symbol.place([20.0, far])];
            symbol.pen.line(arrow, stroke);
            let at = symbol.place([0.0, far]);
            notes(symbol.pen, at, other, [&self.voltage, ""], tone);
            notes(
                symbol.pen,
                symbol.place([0.0, away]),
                side,
                [&self.name, &self.value],
                tone,
            );
        } else if side[1].abs() > 0.5 && !self.name.is_empty() && !self.value.is_empty() {
            // The name at one side, the value at the other one.
            notes(
                symbol.pen,
                symbol.place([0.0, away]),
                side,
                [&self.name, ""],
                tone,
            );
            notes(
                symbol.pen,
                symbol.place([0.0, far]),
                other,
                [&self.value, ""],
                tone,
            );
        } else {
            notes(
                symbol.pen,
                symbol.place([0.0, away]),
                side,
                [&self.name, &self.value],
                tone,
            );
        }
        if !self.current.is_empty() && lead - half >= 12.0 {
            let middle = -f32::midpoint(lead, half);
            let stroke = Stroke::new(tone, Weight::Outline).tip(Tip::Arrow);
            let arrow = [
                symbol.place([middle - 6.0, 0.0]),
                symbol.place([middle + 7.0, 0.0]),
            ];
            symbol.pen.line(arrow, stroke);
            let at = symbol.place([middle, 4.0_f32.copysign(away)]);
            notes(symbol.pen, at, side, [&self.current, ""], tone);
        }
        let ends = [
            [-half, above],
            [half, above],
            [half, -below],
            [-half, -below],
        ];
        Area::Region(vec![ends.map(|end| symbol.place(end)).to_vec()])
    }

    /// Draws a part at one point and its texts, and returns where it is hit.
    fn draw_at(&self, symbol: &mut Symbol<'_, '_>, kind: DeviceKind) -> Area {
        symbol.device(kind);
        // The box of the symbol, and where its texts stand in which direction.
        let (low, high, beside, side) = match kind {
            DeviceKind::Ground => ([-11.0, -20.0], [11.0, 0.0], [0.0, -20.0], [0.0, -1.0]),
            DeviceKind::Supply => ([-9.0, 0.0], [9.0, 12.0], [0.0, 12.0], [0.0, 1.0]),
            DeviceKind::Terminal => ([-6.0, -6.0], [6.0, 6.0], [-4.0, 0.0], [-1.0, 0.0]),
            DeviceKind::OpAmp => ([-34.0, -40.0], [36.0, 40.0], [12.0, 20.0], [0.4, 1.0]),
            DeviceKind::Transformer => ([-18.0, -24.0], [18.0, 24.0], [0.0, 24.0], [0.0, 1.0]),
            _ => ([-24.0, -24.0], [4.0, 24.0], [4.0, 0.0], [1.0, 0.0]),
        };
        let direction = |[u, v]: [f32; 2]| [0, 1].map(|i| u * symbol.along[i] + v * symbol.up[i]);
        // An operational amplifier has its name within it, where there is room.
        if kind == DeviceKind::OpAmp {
            let middle = symbol.place([-10.0, 0.0]);
            write(
                symbol.pen,
                middle,
                Anchor::Middle,
                &self.name,
                Type::Label,
                self.tone,
            );
            let (at, side) = (symbol.place(beside), direction(side));
            notes(symbol.pen, at, side, [&self.value, ""], self.tone);
        } else {
            let (at, side) = (symbol.place(beside), direction(side));
            notes(symbol.pen, at, side, [&self.name, &self.value], self.tone);
        }
        let ends = [low, high].map(|end| symbol.place(end));
        let [a, b] = ends.map(|[x, y]| [x, y, 0.0, 0.0]);
        Area::Rect(around(a, b))
    }
}

impl Circuit {
    fn kind(&self, at: usize) -> &'static str {
        match self.parts[at].shape {
            Stand::Between(kind, ..) => part_word(kind),
            Stand::At(kind, ..) => device_word(kind),
        }
    }

    /// The name that is read out: its own one, else what it is.
    fn name(&self, at: usize, pen: &Sketch<'_>) -> String {
        match self.parts[at].name.as_str() {
            "" => pen.words(self.kind(at), &[]),
            name => spoken(pen, name),
        }
    }

    fn detail(&self, at: usize, names: &[String], pen: &Sketch<'_>) -> String {
        let part = &self.parts[at];
        let mut told = Vec::new();
        if !part.name.is_empty() {
            told.push(pen.words(self.kind(at), &[]));
        }
        if part.adjustable {
            told.push(pen.words("adjustable", &[]));
        }
        for text in [&part.value, &part.current, &part.voltage] {
            told.push(spoken(pen, text));
        }
        let names = listed(pen, self.joined(at).map(|other| names[other].clone()));
        if !names.is_empty() {
            told.push(pen.words("connected to {names}", &[("names", &names)]));
        }
        said(&told)
    }
}

impl Picture for Circuit {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let wire = Stroke::new(Tone::Ink, Weight::Outline);
        for points in &self.wires {
            pen.line(points.iter().map(|p| place(*p)).collect::<Vec<_>>(), wire);
        }
        // Once for all, because every part may be connected to every other one.
        let names: Vec<String> = (0..self.parts.len()).map(|at| self.name(at, pen)).collect();
        for (at, part) in self.parts.iter().enumerate() {
            let norm = self.norm;
            let area = match part.shape {
                Stand::Between(kind, from, to) => {
                    let (from, to) = (place(from), place(to));
                    let way = [to[0] - from[0], to[1] - from[1]];
                    let long = way[0].hypot(way[1]);
                    let along = way.map(|v| v / long);
                    let mut symbol = Symbol {
                        pen: &mut *pen,
                        at: [0, 1].map(|i| f32::midpoint(from[i], to[i])),
                        along,
                        up: [along[1], -along[0]],
                        tone: part.tone,
                        norm,
                    };
                    part.draw_between(&mut symbol, kind, long)
                }
                Stand::At(kind, at, turn) => {
                    let up = if part.flipped { [0, 1] } else { [0, -1] };
                    let mut symbol = Symbol {
                        pen: &mut *pen,
                        at: place(at),
                        along: turned([1, 0], turn).map(|v| v as f32),
                        up: turned(up, turn).map(|v| v as f32),
                        tone: part.tone,
                        norm,
                    };
                    part.draw_at(&mut symbol, kind)
                }
            };
            let detail = self.detail(at, &names, pen);
            pen.part(&part.id, names[at].clone(), detail, area);
            pen.movable(&part.id, [STEP; 2], 1.0);
        }
        for joint in &self.joints {
            let [x, y] = place(*joint);
            pen.line([[x - 0.1, y], [x, y]], wire.tip(Tip::Dot));
        }
        let count = self.parts.len().to_string();
        pen.summarize(pen.words("Parts: {count}", &[("count", &count)]));
    }
}
