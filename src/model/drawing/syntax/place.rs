//! Where the boxes and tracks of syntax diagrams stand.
//!
//! The main track runs to the right. What can be left out has a track above it, what is repeated one
//! below it that runs back, and of several ways the middle one stays on the main track.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::{Grammar, Syntax};

/// The height of a box.
const BOX: f64 = 28.0;
/// The space between the edge of a box and its letters.
const INSET: f64 = 12.0;
/// The track into a box, with room for the tip of its arrow.
const LEAD: f64 = 20.0;
/// The track between a box and the next junction.
const TAIL: f64 = 10.0;
/// The radius of a corner of a track.
const CORNER: f64 = 8.0;
/// The least track beside a corner, so that it is as round as the others.
const TURN: f64 = 2.0 * CORNER;
/// The space between boxes and the track that goes around them.
const LANE: f64 = 12.0;
/// The space between two ways.
const WAYS: f64 = 12.0;
/// The room of a line of text beside a track.
const LINE: f64 = 18.0;
/// The space between the name of a rule and its diagram.
const BELOW_NAME: f64 = 12.0;
/// The space between two rules.
const BETWEEN: f64 = 36.0;

/// What a box of a diagram stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SyntaxBoxKind {
    /// Letters that stand there exactly so: a box with round ends.
    Literal,
    /// Another rule: a box with corners.
    Rule,
    /// Letters described in words: a box with cut corners.
    Described,
}

/// A box of a diagram.
#[derive(Clone, Debug, PartialEq)]
pub struct SyntaxBox {
    /// What it stands for.
    pub kind: SyntaxBoxKind,
    /// Its letters.
    pub text: String,
    /// The index of its rule.
    pub rule: usize,
    /// Left, top, width and height.
    pub area: [f64; 4],
}

/// A track of a diagram, with right angles that are drawn round.
#[derive(Clone, Debug, PartialEq)]
pub struct SyntaxTrack {
    /// Its points in the direction of reading.
    pub points: Vec<[f64; 2]>,
    /// Whether it ends in an arrow.
    pub arrow: bool,
}

/// The name of a rule over its diagram, or how often something is repeated.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SyntaxNote {
    /// The name of the rule with this index.
    Name(usize),
    /// So many times.
    Times(u32),
}

/// Where the parts of all diagrams of a grammar stand, in points from the top left.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SyntaxPlaces {
    /// The boxes, rule by rule in the direction of reading.
    pub boxes: Vec<SyntaxBox>,
    /// The tracks.
    pub tracks: Vec<SyntaxTrack>,
    /// The texts without a box: the middle of their left edge for a name, of their upper edge for others.
    pub notes: Vec<(SyntaxNote, [f64; 2])>,
    /// The area of each rule with its name: left, top, width and height.
    pub rules: Vec<[f64; 4]>,
}

impl SyntaxPlaces {
    /// The radius of the corners of a track.
    pub const CORNER: f64 = CORNER;

    /// Width and height of all rules together.
    pub fn size(&self) -> [f64; 2] {
        self.rules.iter().fold([0.0; 2], |[w, h], a| {
            [f64::max(w, a[0] + a[2]), f64::max(h, a[1] + a[3])]
        })
    }
}

type Measure<'a> = &'a dyn Fn(&str, SyntaxBoxKind) -> f64;

/// A part of a diagram. It begins at the origin and ends at its right edge.
#[derive(Default)]
struct Piece {
    width: f64,
    /// How far it reaches above and below the point where it begins.
    up: f64,
    down: f64,
    /// How far below its begin it ends.
    exit: f64,
    /// The part of the width behind its end, in rows of which the last one is not the longest.
    spare: f64,
    boxes: Vec<SyntaxBox>,
    tracks: Vec<SyntaxTrack>,
    times: Vec<(u32, [f64; 2])>,
}

impl Piece {
    fn track(&mut self, points: &[[f64; 2]], arrow: bool) {
        self.tracks.push(SyntaxTrack {
            points: points.to_vec(),
            arrow,
        });
    }

    /// Takes over what another piece draws, and the height that it needs.
    fn put(&mut self, piece: Piece, at: [f64; 2]) {
        self.up = self.up.max(piece.up - at[1]);
        self.down = self.down.max(piece.down + at[1]);
        let moved = |p: [f64; 2]| [p[0] + at[0], p[1] + at[1]];
        self.boxes.extend(piece.boxes.into_iter().map(|mut b| {
            let [x, y, w, h] = b.area;
            let [x, y] = moved([x, y]);
            b.area = [x, y, w, h];
            b
        }));
        self.tracks.extend(piece.tracks.into_iter().map(|mut t| {
            t.points.iter_mut().for_each(|p| *p = moved(*p));
            t
        }));
        let times = piece.times.into_iter();
        self.times.extend(times.map(|(n, p)| (n, moved(p))));
    }

    /// The same piece read from right to left.
    fn turned(mut self) -> Piece {
        let width = self.width;
        for b in &mut self.boxes {
            b.area[0] = width - b.area[0] - b.area[2];
        }
        for p in self.tracks.iter_mut().flat_map(|t| &mut t.points) {
            p[0] = width - p[0];
        }
        for (_, p) in &mut self.times {
            p[0] = width - p[0];
        }
        self
    }
}

/// How wide a part is on one line.
fn width(part: &Syntax, measure: Measure<'_>) -> f64 {
    let boxed = |text: &str, kind| LEAD + box_width(text, kind, measure);
    match part {
        Syntax::Nothing => 0.0,
        Syntax::Literal(text) => boxed(text, SyntaxBoxKind::Literal),
        Syntax::Rule(text) => boxed(text, SyntaxBoxKind::Rule),
        Syntax::Described(text) => boxed(text, SyntaxBoxKind::Described),
        Syntax::Sequence(parts) => parts.iter().map(|p| width(p, measure)).sum(),
        Syntax::Choice(ways) => {
            let ways = ways.iter().map(|p| width(p, measure));
            ways.fold(0.0, f64::max) + CHOICE
        }
        Syntax::Optional(body) => match &**body {
            choice @ Syntax::Choice(_) => width(choice, measure),
            body => width(body, measure) + AROUND,
        },
        Syntax::Repeat { body, between } => {
            let between = between.as_deref().map_or(0.0, |b| width(b, measure) + BACK);
            f64::max(width(body, measure), between) + AROUND
        }
        Syntax::Times { body, .. } => width(body, measure) + AROUND,
    }
}

/// What a track around a part takes of the width.
const AROUND: f64 = TAIL + TAIL;
/// What a part on the track back takes more than one on the way there, for the corners at its sides.
const BACK: f64 = 2.0 * TURN - TAIL;
/// What the tracks to several ways take of the width.
const CHOICE: f64 = TAIL + CORNER + TAIL + CORNER;
/// What the tracks between rows take of the width.
const ROWS: f64 = TURN + TURN + CORNER;

fn box_width(text: &str, kind: SyntaxBoxKind, measure: Measure<'_>) -> f64 {
    f64::max(BOX, measure(text, kind) + 2.0 * INSET).ceil()
}

struct Placer<'a> {
    rule: usize,
    measure: Measure<'a>,
}

impl Placer<'_> {
    fn part(&self, part: &Syntax, room: f64) -> Piece {
        match part {
            Syntax::Nothing => Piece::default(),
            Syntax::Literal(text) => self.boxed(text, SyntaxBoxKind::Literal),
            Syntax::Rule(text) => self.boxed(text, SyntaxBoxKind::Rule),
            Syntax::Described(text) => self.boxed(text, SyntaxBoxKind::Described),
            Syntax::Sequence(parts) => {
                let mut piece = self.sequence(parts, room);
                let (from, end) = (piece.width - piece.spare, piece.exit);
                if piece.spare > 0.0 {
                    piece.track(&[[from, end], [piece.width, end]], false);
                    piece.spare = 0.0;
                }
                piece
            }
            Syntax::Choice(ways) => {
                let ways: Vec<&Syntax> = ways.iter().collect();
                self.choice(&ways, (ways.len().max(1) - 1) / 2, room)
            }
            Syntax::Optional(body) => match &**body {
                Syntax::Choice(ways) => {
                    // The track without a box runs through the middle.
                    let mut ways: Vec<&Syntax> = ways.iter().collect();
                    let main = ways.len().div_ceil(2);
                    ways.insert(main, &Syntax::Nothing);
                    self.choice(&ways, main, room)
                }
                body => self.optional(body, room),
            },
            Syntax::Repeat { body, between } => {
                let back = between
                    .as_deref()
                    .map(|b| self.part(b, room - AROUND - BACK));
                self.repeat(body, back, None, room)
            }
            Syntax::Times { times, body } => self.repeat(body, None, Some(*times), room),
        }
    }

    fn boxed(&self, text: &str, kind: SyntaxBoxKind) -> Piece {
        let width = box_width(text, kind, self.measure);
        let mut piece = Piece {
            width: LEAD + width,
            up: BOX / 2.0,
            down: BOX / 2.0,
            ..Piece::default()
        };
        piece.track(&[[0.0, 0.0], [LEAD, 0.0]], true);
        piece.boxes.push(SyntaxBox {
            kind,
            text: text.to_owned(),
            rule: self.rule,
            area: [LEAD, -BOX / 2.0, width, BOX],
        });
        piece
    }

    /// One part after the other, in several rows if they do not fit into one.
    fn sequence(&self, parts: &[Syntax], room: f64) -> Piece {
        let wide: f64 = parts.iter().map(|p| width(p, self.measure)).sum();
        if wide <= room {
            let pieces = parts.iter().map(|p| self.part(p, f64::INFINITY));
            return row(pieces.collect());
        }
        let room = room - ROWS;
        let (mut rows, mut line, mut used) = (Vec::new(), Vec::new(), 0.0);
        for part in parts {
            let piece = self.part(part, room);
            if used + piece.width > room && !line.is_empty() {
                rows.push(row(std::mem::take(&mut line)));
                used = 0.0;
            }
            used += piece.width;
            line.push(piece);
        }
        rows.push(row(line));
        if rows.len() == 1 {
            return rows.remove(0);
        }
        stack(rows)
    }

    /// A part with a track above it that leaves it out.
    fn optional(&self, body: &Syntax, room: f64) -> Piece {
        let body = self.part(body, room - AROUND);
        let (left, end) = (TAIL, body.exit);
        let right = left + body.width + TAIL;
        let over = -(body.up + LANE);
        let mut piece = Piece {
            width: right,
            up: -over,
            exit: end,
            ..Piece::default()
        };
        piece.track(&[[0.0, 0.0], [left, 0.0]], false);
        piece.track(&[[right - TAIL, end], [right, end]], false);
        let around = [[left, 0.0], [left, over], [right, over], [right, end]];
        piece.track(&around, true);
        piece.put(body, [left, 0.0]);
        piece
    }

    /// A part with a track below it that leads back to its begin.
    fn repeat(&self, body: &Syntax, back: Option<Piece>, times: Option<u32>, room: f64) -> Piece {
        let body = self.part(body, room - AROUND);
        let (left, end) = (TAIL, body.exit);
        let back = back.map(Piece::turned);
        let inner = f64::max(body.width, back.as_ref().map_or(0.0, |b| b.width + BACK));
        let right = left + inner + TAIL;
        let lane = body.down + LANE + back.as_ref().map_or(0.0, |b| b.up);
        let mut piece = Piece {
            width: right,
            down: lane,
            exit: end,
            ..Piece::default()
        };
        piece.track(&[[0.0, 0.0], [left, 0.0]], false);
        piece.track(&[[left + body.width, end], [right, end]], false);
        piece.put(body, [left, 0.0]);
        match back {
            None => {
                let around = [[right, end], [right, lane], [left, lane], [left, 0.0]];
                piece.track(&around, true);
            }
            Some(back) => {
                let from = left + (right - left - back.width) / 2.0;
                let (to, out) = (from + back.width, lane + back.exit);
                piece.track(&[[right, end], [right, lane], [to, lane]], false);
                piece.track(&[[from, out], [left, out], [left, 0.0]], true);
                piece.put(back, [from, lane]);
            }
        }
        if let Some(times) = times {
            let middle = (left + right) / 2.0;
            piece.times.push((times, [middle, lane + 4.0]));
            piece.down = piece.down.max(lane + 4.0 + LINE);
        }
        piece
    }

    /// Ways above and below the one at `main`, which stays on the main track.
    fn choice(&self, ways: &[&Syntax], main: usize, room: f64) -> Piece {
        let ways = ways.iter().map(|w| self.part(w, room - CHOICE));
        let ways: Vec<Piece> = ways.collect();
        let widest = ways.iter().map(|w| w.width).fold(0.0, f64::max);
        let (left, begin) = (TAIL, TAIL + CORNER);
        let right = begin + widest + CORNER + TAIL;
        let end = ways.get(main).map_or(0.0, |w| w.exit);
        // How far each way stands from the main track, away from it in both directions.
        let mut places = vec![0.0; ways.len()];
        for at in main + 1..ways.len() {
            places[at] = places[at - 1] + ways[at - 1].down + WAYS + ways[at].up;
        }
        for at in (0..main).rev() {
            places[at] = places[at + 1] - ways[at + 1].up - WAYS - ways[at].down;
        }
        let mut piece = Piece {
            width: right,
            exit: end,
            ..Piece::default()
        };
        let last = ways.len().max(1) - 1;
        for (at, (way, &y)) in ways.into_iter().zip(&places).enumerate() {
            let (done, out) = (begin + way.width, y + way.exit);
            if at == main {
                piece.track(&[[0.0, 0.0], [begin, 0.0]], false);
                piece.track(&[[done, end], [right, end]], false);
            } else {
                // Only the outermost ways draw the whole track, so that none lies over another.
                let toward = if at < main { TURN } else { -TURN };
                let whole = at == 0 || at == last;
                let from = if whole { 0.0 } else { y + toward };
                let to = if whole { end } else { out + toward };
                piece.track(&[[left, from], [left, y], [begin, y]], false);
                piece.track(&[[done, out], [right, out], [right, to]], whole);
            }
            piece.put(way, [begin, y]);
        }
        piece
    }
}

/// Pieces on one line, each where the one before it ends.
fn row(pieces: Vec<Piece>) -> Piece {
    let mut whole = Piece::default();
    for piece in pieces {
        let at = [whole.width, whole.exit];
        whole.width += piece.width;
        whole.exit += piece.exit;
        whole.put(piece, at);
    }
    whole
}

/// Rows below each other. The track leads from the end of each back to the begin of the next.
fn stack(rows: Vec<Piece>) -> Piece {
    let begin = TURN;
    let widest = rows.iter().map(|r| r.width).fold(0.0, f64::max);
    let left = CORNER;
    let mut whole = Piece {
        width: begin + widest + TURN + CORNER,
        ..Piece::default()
    };
    whole.track(&[[0.0, 0.0], [begin, 0.0]], false);
    let (mut y, mut before) = (0.0, None);
    for row in rows {
        if let Some(from) = before {
            let lane = whole.down + LANE;
            y = lane + LANE + row.up;
            let turn = from + TURN;
            let points = [
                [from, whole.exit],
                [turn, whole.exit],
                [turn, lane],
                [left, lane],
                [left, y],
                [begin, y],
            ];
            whole.track(&points, false);
        }
        before = Some(begin + row.width);
        whole.exit = y + row.exit;
        whole.put(row, [begin, y]);
    }
    whole.spare = whole.width - before.unwrap_or(begin);
    whole
}

/// Tracks that continue each other in the same direction become one, so that corners between them are
/// as round as all others.
fn join(tracks: Vec<SyntaxTrack>) -> Vec<SyntaxTrack> {
    // Two places are the same if they round to the same hundredth of a point.
    let key = |[x, y]: [f64; 2]| ((x * 100.0).round() as i64, (y * 100.0).round() as i64);
    let way = |a: [f64; 2], b: [f64; 2]| {
        let sign = |v: f64| (v > 0.005) as i8 - (v < -0.005) as i8;
        (sign(b[0] - a[0]), sign(b[1] - a[1]))
    };
    let begin = |t: &SyntaxTrack| (key(t.points[0]), way(t.points[0], t.points[1]));
    let end = |t: &SyntaxTrack| {
        let last = t.points.len() - 1;
        let at = way(t.points[last - 1], t.points[last]);
        (key(t.points[last]), at)
    };
    let starts: BTreeMap<_, _> = tracks
        .iter()
        .enumerate()
        .map(|(n, t)| (begin(t), n))
        .collect();
    let next: Vec<Option<usize>> = tracks
        .iter()
        .map(|t| starts.get(&end(t)).copied().filter(|_| !t.arrow))
        .collect();
    let followed: BTreeSet<usize> = next.iter().flatten().copied().collect();
    let first = (0..tracks.len()).filter(|n| !followed.contains(n));
    let whole = first.map(|n| {
        let mut track = tracks[n].clone();
        let mut at = n;
        for _ in 0..tracks.len() {
            let Some(after) = next[at] else { break };
            track.points.pop();
            track.points.extend(&tracks[after].points[1..]);
            track.arrow = tracks[after].arrow;
            at = after;
        }
        track
    });
    whole.collect()
}

/// Places all rules, one below the other.
pub(super) fn places(grammar: &Grammar, room: Option<f64>, measure: Measure<'_>) -> SyntaxPlaces {
    // Rules use the same words again and again, and each is asked for on several levels.
    let known = RefCell::new(HashMap::<SyntaxBoxKind, HashMap<String, f64>>::new());
    let measure = |text: &str, kind| {
        let width = known.borrow().get(&kind).and_then(|k| k.get(text)).copied();
        width.unwrap_or_else(|| {
            let width = measure(text, kind);
            let mut known = known.borrow_mut();
            known
                .entry(kind)
                .or_default()
                .insert(text.to_owned(), width);
            width
        })
    };
    let measure: Measure<'_> = &measure;
    let mut places = SyntaxPlaces::default();
    let mut top = 0.0;
    let room = room.map_or(f64::INFINITY, |r| f64::max(r, 0.0) - 2.0 * LEAD);
    for (at, rule) in grammar.rules().iter().enumerate() {
        let placer = Placer { rule: at, measure };
        let mut line = Piece::default();
        line.track(&[[0.0, 0.0], [LEAD, 0.0]], false);
        let body = match rule.body() {
            Syntax::Sequence(parts) => placer.sequence(parts, room),
            body => placer.part(body, room),
        };
        let (from, end) = (LEAD + body.width - body.spare, body.exit);
        let longest = LEAD + body.width;
        line.put(body, [LEAD, 0.0]);
        line.track(&[[from, end], [from + LEAD, end]], true);
        line.width = longest.max(from + LEAD);
        let y = top + LINE + BELOW_NAME + line.up;
        places
            .notes
            .push((SyntaxNote::Name(at), [0.0, top + LINE / 2.0]));
        let bottom = y + line.down;
        places.rules.push([0.0, top, line.width, bottom - top]);
        let mut whole = Piece::default();
        whole.put(line, [0.0, y]);
        places.boxes.extend(whole.boxes);
        places.tracks.extend(join(whole.tracks));
        let times = whole.times.into_iter();
        let times = times.map(|(times, at)| (SyntaxNote::Times(times), at));
        places.notes.extend(times);
        top = bottom + BETWEEN;
    }
    places
}
