//! The drawing of a structure: bonds that end before the letters, second lines inside rings, wedges.

use std::f32::consts::{PI, TAU};

use super::letters::{Level, Run, ink, minus as signed, runs, set, shadow};
use super::place::{Point, far, heading, middle, minus, plus, toward};
use super::sketch::{CAPITAL, Line, Measure, Patch, Sketch, Word};
use super::structure::{Aromatic, Atom, Carbons, Look, Order, Side, Structure, StructureLook};

/// The length of a bond in sizes of the letters.
const BOND: f32 = 2.1;
/// The width of a line in sizes of the letters.
const WIDTH: f32 = 0.085;
/// The distance between the lines of a double bond, in lengths of a bond.
const DOUBLE: f32 = 0.17;
/// The wide end of a wedge, in lengths of a bond.
const WEDGE: f32 = 0.2;
/// The room between a letter and a bond, in sizes of the letters.
const ROOM: f32 = 0.17;
/// The lines of a hashed wedge.
const HASHES: usize = 6;

/// The letters of an atom around its own place.
#[derive(Default)]
struct Label {
    words: Vec<Word>,
    /// The middle of each piece, from the piece at which the atom stands.
    pieces: Vec<f32>,
}

struct Desk<'a> {
    made: &'a Structure,
    look: StructureLook,
    size: f32,
    labels: Vec<Label>,
    at: Vec<Point>,
    around: Vec<Vec<usize>>,
    out: Sketch,
}

/// Draws a structure.
pub(super) fn draw(
    made: &Structure,
    size: f32,
    look: StructureLook,
    measure: Measure<'_>,
) -> Sketch {
    let size = if size.is_finite() {
        size.clamp(1.0, 400.0)
    } else {
        14.0
    };
    let bond = BOND * size;
    let around = made.around();
    // On paper y goes down.
    let mut at: Vec<Point> = made
        .atoms
        .iter()
        .map(|a| [a.at[0] * bond, -a.at[1] * bond])
        .collect();
    let labels: Vec<Label> = (0..made.atoms.len())
        .map(|atom| label(made, atom, &around[atom], &at, look, size, measure))
        .collect();
    // Labels of several letters push what hangs on their ends apart.
    for (atom, own) in made.atoms.iter().enumerate() {
        if let Some(hook) = own.hook {
            let plain = [made.atoms[hook.from].at, own.at].map(|[x, y]| [x * bond, -y * bond]);
            let offset = labels[hook.from]
                .pieces
                .get(hook.pieces[0])
                .copied()
                .unwrap_or(0.0);
            at[atom] = plus(at[hook.from], minus(plain[1], plain[0]));
            at[atom][0] += offset;
        }
    }
    let mut desk = Desk {
        made,
        look,
        size,
        labels,
        at,
        around,
        out: Sketch::default(),
    };
    for number in 0..made.bonds.len() {
        desk.bond(number);
    }
    desk.circles();
    desk.letters();
    let heights = middle(desk.at.iter().copied());
    desk.out.baseline = heights[1] + CAPITAL * size / 2.0;
    desk.out.framed()
}

/// Whether a carbon atom gets its letter.
fn shows(made: &Structure, atom: &Atom, bonds: &[usize], look: StructureLook) -> bool {
    if atom.symbol != "C" || atom.charge != 0 || atom.isotope != 0 || bonds.is_empty() {
        return true;
    }
    let order = |b: &usize| made.bonds[*b].order;
    match look.carbons {
        Carbons::All => true,
        Carbons::Ends if bonds.len() == 1 => true,
        // Between two double bonds nothing would show that there is an atom.
        _ => bonds.len() == 2 && bonds.iter().all(|b| order(b) == Order::Double),
    }
}

fn label(
    made: &Structure,
    number: usize,
    bonds: &[usize],
    at: &[Point],
    look: StructureLook,
    size: f32,
    measure: Measure<'_>,
) -> Label {
    let atom = &made.atoms[number];
    let up = CAPITAL * size / 2.0;
    if let Some(written) = &atom.written {
        return pieces(
            written,
            atom.hook.map_or(0, |h| h.pieces[1]),
            size,
            up,
            measure,
        );
    }
    if !shows(made, atom, bonds, look) {
        return Label::default();
    }
    let color = ink(&atom.symbol);
    let mut own = Vec::new();
    if atom.isotope > 0 {
        own.push(Run::new(atom.isotope.to_string(), Level::Above));
    }
    let before = own.len();
    own.push(Run::new(atom.symbol.clone(), Level::Line));
    let mut hydrogen = Vec::new();
    if atom.hydrogens > 0 {
        hydrogen.push(Run::new("H", Level::Line));
        if atom.hydrogens > 1 {
            hydrogen.push(Run::new(atom.hydrogens.to_string(), Level::Below));
        }
    }
    let charge = match atom.charge {
        0 => None,
        1 => Some("+".to_owned()),
        -1 => Some(signed("-")),
        c if c > 0 => Some(format!("{c}+")),
        c => Some(signed(&format!("{}-", -i16::from(c)))),
    };
    let charge = charge.map(|c| Run::new(c, Level::Above));
    // Alone, the usual way of writing decides: H2O and HCl, but NH3.
    let first = matches!(
        &*atom.symbol,
        "O" | "S" | "Se" | "Te" | "F" | "Cl" | "Br" | "I"
    );
    let place = match bonds {
        [] if first && atom.charge == 0 => Free::Left,
        _ => free_side(at, number, made, bonds),
    };
    let (mut words, _) = set(&own, size, color, measure);
    let wide = words[before].width;
    let left = words[before].at[0] + wide / 2.0;
    words.iter_mut().for_each(|w| w.at[0] -= left);
    let mut end = wide / 2.0;
    if !hydrogen.is_empty() {
        let (mut more, width) = set(&hydrogen, size, color, measure);
        let [dx, dy] = match place {
            Free::Right => [end, 0.0],
            Free::Left => [-left - width, 0.0],
            Free::Below => [-more[0].width / 2.0, 1.05 * size],
            Free::Above => [-more[0].width / 2.0, -1.05 * size],
        };
        for word in &mut more {
            word.at = plus(word.at, [dx, dy]);
        }
        if place == Free::Right {
            end += width;
        }
        words.extend(more);
    }
    if let Some(charge) = charge {
        let (mut more, _) = set(&[charge], size, color, measure);
        more.iter_mut().for_each(|w| w.at[0] += end);
        words.extend(more);
    }
    words.iter_mut().for_each(|w| w.at[1] += up);
    Label {
        words,
        pieces: vec![0.0],
    }
}

/// The letters of a label that the host wrote; `entry` is the piece that stands at the place.
fn pieces(written: &[String], entry: usize, size: f32, up: f32, measure: Measure<'_>) -> Label {
    let mut out = Label::default();
    let mut x = 0.0;
    for piece in written {
        let letters: Vec<char> = piece.chars().collect();
        let runs = runs(&letters, 0, letters.len()).unwrap_or_default();
        let name = runs.iter().find(|r| r.level == Level::Line);
        let (words, width) = set(
            &runs,
            size,
            name.map_or_else(Default::default, |r| ink(&r.text)),
            measure,
        );
        // A bond meets the letters of an atom, not the numbers behind them.
        let main = words.iter().find(|w| w.size >= size);
        out.pieces
            .push(x + main.map_or(width / 2.0, |w| w.at[0] + w.width / 2.0));
        out.words.extend(words.into_iter().map(|mut w| {
            w.at = plus(w.at, [x, up]);
            w
        }));
        x += width;
    }
    let zero = out
        .pieces
        .get(entry)
        .or(out.pieces.last())
        .copied()
        .unwrap_or(0.0);
    out.pieces.iter_mut().for_each(|p| *p -= zero);
    out.words.iter_mut().for_each(|w| w.at[0] -= zero);
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Free {
    Right,
    Left,
    Below,
    Above,
}

/// The side of an atom on which its hydrogen has the most room.
fn free_side(at: &[Point], atom: usize, made: &Structure, bonds: &[usize]) -> Free {
    let bonds = bonds
        .iter()
        .map(|b| heading(at[atom], at[made.bonds[*b].other(atom)]));
    let bonds: Vec<f32> = bonds.collect();
    let near = |angle: f32| {
        let all = bonds.iter().map(|b| (b - angle).cos());
        all.fold(-1.0_f32, f32::max)
    };
    let sides = [
        (Free::Right, near(0.0)),
        (Free::Left, near(PI)),
        (Free::Below, near(PI / 2.0)),
        (Free::Above, near(-PI / 2.0)),
    ];
    let good = sides.iter().find(|s| s.1 < 0.4);
    let least = sides.iter().min_by(|a, b| a.1.total_cmp(&b.1));
    good.or(least).map_or(Free::Right, |s| s.0)
}

impl Desk<'_> {
    fn width(&self) -> f32 {
        WIDTH * self.size
    }

    fn line(&mut self, points: Vec<Point>) {
        let width = self.width();
        self.out.lines.push(Line {
            points,
            width,
            dashed: false,
        });
    }

    /// Where a bond begins at an atom, and how far it has to stay away from its letters.
    fn end(&self, atom: usize, piece: Option<usize>, way: f32) -> (Point, f32) {
        let label = &self.labels[atom];
        let mut from = self.at[atom];
        let offset = piece
            .and_then(|p| label.pieces.get(p))
            .copied()
            .unwrap_or(0.0);
        from[0] += offset;
        let [dx, dy] = toward(way);
        let mut gap = 0.0_f32;
        for word in &label.words {
            let [left, top, right, bottom] = shadow(word, ROOM * self.size);
            let (left, right) = (left - offset, right - offset);
            // The part of the ray from the atom that lies inside of the box.
            let across = |d: f32, low: f32, high: f32| {
                if d.abs() < 1e-4 {
                    let inside = low <= 0.0 && high >= 0.0;
                    return if inside {
                        (f32::MIN, f32::MAX)
                    } else {
                        (1.0, 0.0)
                    };
                }
                let (a, b) = (low / d, high / d);
                (a.min(b), a.max(b))
            };
            let (x, y) = (across(dx, left, right), across(dy, top, bottom));
            let (enters, leaves) = (x.0.max(y.0), x.1.min(y.1));
            if enters < leaves && leaves > 0.0 && enters < 0.6 * BOND * self.size {
                gap = gap.max(leaves);
            }
        }
        (from, gap)
    }

    fn bond(&mut self, number: usize) {
        let bond = &self.made.bonds[number];
        if bond.order == Order::None {
            return;
        }
        let [a, b] = bond.ends;
        let middle_of = |atom: usize, piece: Option<usize>| self.end(atom, piece, 0.0).0;
        let (from, to) = (middle_of(a, bond.pieces[0]), middle_of(b, bond.pieces[1]));
        let long = far(from, to);
        if long < 1e-3 {
            return;
        }
        let way = heading(from, to);
        let (_, first) = self.end(a, bond.pieces[0], way);
        let (_, last) = self.end(b, bond.pieces[1], way + PI);
        // Something is left of every bond, however wide the letters are.
        let most = 0.8 * long;
        let share = (most / (first + last).max(1e-3)).min(1.0);
        let gaps = [first * share, last * share];
        let axis = Axis {
            from,
            to,
            way,
            gaps,
            long,
        };
        match bond.look {
            Look::Wedge => self.wedge(axis, false),
            Look::Hollow => self.wedge(axis, true),
            Look::Hashed => self.hashes(axis),
            Look::Wavy => self.wave(axis),
            Look::Dashed => {
                let width = self.width();
                self.out.lines.push(Line {
                    points: axis.beside(0.0, gaps).to_vec(),
                    width,
                    dashed: true,
                });
            }
            Look::Plain => self.plain(number, axis),
        }
    }

    fn plain(&mut self, number: usize, axis: Axis) {
        let made = self.made;
        let bond = &made.bonds[number];
        let apart = DOUBLE * BOND * self.size;
        let circled = self.look.aromatic == Aromatic::Circle
            && made
                .aromatic
                .iter()
                .any(|r| bond.ends.iter().all(|e| r.contains(e)));
        match bond.order {
            Order::Double if circled => self.line(axis.beside(0.0, axis.gaps).to_vec()),
            Order::Double => {
                let side = self.side(number, axis);
                if side == 0.0 {
                    for half in [-apart / 2.0, apart / 2.0] {
                        self.line(axis.beside(half, axis.gaps).to_vec());
                    }
                    return;
                }
                self.line(axis.beside(0.0, axis.gaps).to_vec());
                // The inner line is shorter, so that it does not meet those beside it.
                let short = |end: usize| {
                    let atom = bond.ends[end];
                    let bare = self.labels[atom].words.is_empty() && self.around[atom].len() > 1;
                    if bare { 0.62 * apart } else { axis.gaps[end] }
                };
                let inner = axis.beside(side * apart, [short(0), short(1)]).to_vec();
                self.line(inner);
            }
            Order::Triple => {
                for part in [-apart, 0.0, apart] {
                    self.line(axis.beside(part * 0.85, axis.gaps).to_vec());
                }
            }
            Order::Quadruple => {
                for part in [-1.2, -0.4, 0.4, 1.2] {
                    self.line(axis.beside(part * apart, axis.gaps).to_vec());
                }
            }
            _ => self.line(axis.beside(0.0, axis.gaps).to_vec()),
        }
    }

    /// The side of the second line: 1 to the right of the way on paper, -1 to the left, 0 where
    /// both lines stand beside the axis.
    fn side(&self, number: usize, axis: Axis) -> f32 {
        let bond = &self.made.bonds[number];
        match bond.side {
            Side::Middle => return 0.0,
            Side::Left => return -1.0,
            Side::Right => return 1.0,
            Side::Free => {}
        }
        let has = |ring: &&Vec<usize>| bond.ends.iter().all(|e| ring.contains(e));
        let made = self.made;
        let benzene = made
            .aromatic
            .iter()
            .filter(has)
            .min_by_key(|r| r.len().abs_diff(6));
        // A line inside a large ring would stand on the wrong side of its corners.
        let small = made.rings.iter().filter(has).filter(|r| r.len() <= 8);
        let small = small.min_by_key(|r| (r.len().abs_diff(6), r.len()));
        if let Some(ring) = benzene.or(small) {
            let centre = middle(ring.iter().map(|a| self.at[*a]));
            return axis.side(centre).signum();
        }
        let mut sum = 0.0;
        for end in bond.ends {
            let mut others = self.around[end].iter().filter(|b| **b != number).peekable();
            if others.peek().is_none() {
                return 0.0;
            }
            let places = others.map(|b| self.at[self.made.bonds[*b].other(end)]);
            let side: f32 = places.map(|p| axis.side(p).signum()).sum();
            sum += side;
        }
        if sum < -0.5 { -1.0 } else { 1.0 }
    }

    fn wedge(&mut self, axis: Axis, hollow: bool) {
        let half = WEDGE * BOND * self.size / 2.0;
        let [tip, _] = axis.beside(0.0, axis.gaps);
        let [_, left] = axis.beside(-half, axis.gaps);
        let [_, right] = axis.beside(half, axis.gaps);
        if hollow {
            self.line(vec![tip, left, right, tip]);
        } else {
            // The tip is as wide as a line, so that it does not fade.
            let thin = self.width() / 2.0;
            let [a, _] = axis.beside(-thin, axis.gaps);
            let [b, _] = axis.beside(thin, axis.gaps);
            self.out.patches.push(Patch(vec![a, left, right, b]));
        }
    }

    fn hashes(&mut self, axis: Axis) {
        let half = WEDGE * BOND * self.size / 2.0;
        let [tip, end] = axis.beside(0.0, axis.gaps);
        let across = toward(axis.way + PI / 2.0);
        for step in 1..=HASHES {
            let share = step as f32 / HASHES as f32;
            let at = plus(tip, minus(end, tip).map(|v| v * share));
            let wide = across.map(|v| v * half * (0.15 + 0.85 * share));
            self.line(vec![minus(at, wide), plus(at, wide)]);
        }
    }

    fn wave(&mut self, axis: Axis) {
        let [from, to] = axis.beside(0.0, axis.gaps);
        let across = toward(axis.way + PI / 2.0);
        let points = (0..=32).map(|i| {
            let share = i as f32 / 32.0;
            let off = (share * 4.0 * TAU).sin() * 0.11 * self.size;
            plus(
                plus(from, minus(to, from).map(|v| v * share)),
                across.map(|v| v * off),
            )
        });
        let points = points.collect();
        self.line(points);
    }

    fn circles(&mut self) {
        let bond = BOND * self.size;
        let arc = |centre: Point, radius: f32, [from, to]: [f32; 2]| {
            let points = (0..=64).map(|i| {
                let angle = -(from + (to - from) * i as f32 / 64.0).to_radians();
                plus(centre, toward(angle).map(|v| v * radius))
            });
            points.collect::<Vec<Point>>()
        };
        for circle in &self.made.circles {
            let own = self.made.atoms[circle.from].at;
            let [x, y] = minus(circle.middle, own);
            let centre = plus(self.at[circle.from], [x * bond, -y * bond]);
            self.line(arc(centre, circle.radius * bond, circle.angles));
        }
        if self.look.aromatic == Aromatic::Circle {
            for ring in &self.made.aromatic {
                let centre = middle(ring.iter().map(|a| self.at[*a]));
                let radius = 0.5 / (PI / ring.len() as f32).sin() * 0.62;
                self.line(arc(centre, radius * bond, [0.0, 360.0]));
            }
        }
    }

    fn letters(&mut self) {
        for (label, at) in self.labels.iter().zip(&self.at) {
            for word in &label.words {
                let mut word = word.clone();
                word.at = plus(word.at, *at);
                if !self.look.colored {
                    word.ink = super::Ink::Text;
                }
                self.out.words.push(word);
            }
        }
    }
}

/// The line between two atoms, with the room that their letters take.
#[derive(Clone, Copy)]
struct Axis {
    from: Point,
    to: Point,
    way: f32,
    gaps: [f32; 2],
    long: f32,
}

impl Axis {
    /// A line at a distance to the right of the axis on paper, shortened at both ends.
    fn beside(&self, off: f32, [first, last]: [f32; 2]) -> [Point; 2] {
        let along = toward(self.way);
        let across = toward(self.way + PI / 2.0).map(|v| v * off);
        let from = plus(self.from, along.map(|v| v * first));
        let to = plus(self.to, along.map(|v| v * -last));
        [plus(from, across), plus(to, across)]
    }

    /// On which side of the axis a place lies; positive is to the right on paper.
    fn side(&self, [x, y]: Point) -> f32 {
        let [dx, dy] = minus(self.to, self.from);
        (dx * (y - self.from[1]) - dy * (x - self.from[0])) / self.long
    }
}
