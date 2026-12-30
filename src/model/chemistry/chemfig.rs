//! The reader of the notation of chemfig: atoms with angles between them, branches and rings.
//!
//! The rules for angles are those of the package: 0 is to the right, a whole number counts steps
//! of 45 degrees, `:` gives degrees and `::` degrees from the bond before.

use super::letters::{partner, runs};
use super::place::far;
use super::structure::{Atom, Bond, Circle, Hook, Look, Order, Side, Structure};
use super::{ChemistryError, MAX_ATOMS, MAX_DEPTH, characters, rings};

/// The longest bond and the largest ring.
const LONGEST: f32 = 20.0;
const LARGEST: u32 = 60;

/// What a bracket before a molecule or branch sets for its bonds.
#[derive(Clone, Copy)]
struct Usual {
    angle: f32,
    length: f32,
    pieces: [Option<usize>; 2],
}

/// A bond with its sign and options.
struct Stroke {
    order: Order,
    look: Look,
    side: Side,
    /// Whether the wide end of the wedge is at the first atom.
    back: bool,
    angle: Option<Angle>,
    length: Option<f32>,
    pieces: [Option<usize>; 2],
}

#[derive(Clone, Copy)]
enum Angle {
    Fixed(f32),
    /// From the bond before.
    Turn(f32),
}

/// The ring that is being read.
#[derive(Clone, Copy)]
struct Round {
    count: u32,
    first: usize,
    /// What is added to the angle of the first bond.
    start: f32,
    done: u32,
}

/// Where the reader stands.
#[derive(Clone, Copy)]
struct Place {
    atom: Option<usize>,
    /// The angle of the last bond.
    before: f32,
    /// Whether a bond was drawn yet.
    begun: bool,
}

struct Reader {
    letters: Vec<char>,
    next: usize,
    made: Structure,
    hooks: Vec<(String, usize)>,
}

pub(super) fn read(source: &str) -> Result<Structure, ChemistryError> {
    let mut letters = characters(source)?;
    let mut next = 0;
    let head: Vec<char> = r"\chemfig{".chars().collect();
    let start = letters.iter().position(|c| !c.is_whitespace()).unwrap_or(0);
    if letters[start..].starts_with(&head) {
        next = start + head.len();
        let end = partner(&letters, next - 1)?;
        letters.truncate(end);
    }
    let mut reader = Reader {
        letters,
        next,
        made: Structure {
            atoms: Vec::new(),
            bonds: Vec::new(),
            aromatic: Vec::new(),
            circles: Vec::new(),
            rings: Vec::new(),
            sides: Vec::new(),
            unshown: 0,
        },
        hooks: Vec::new(),
    };
    let usual = Usual {
        angle: 0.0,
        length: 1.0,
        pieces: [None; 2],
    };
    let place = Place {
        atom: None,
        before: 0.0,
        begun: false,
    };
    reader.molecule(place, usual, None, 0)?;
    if reader.next < reader.letters.len() {
        return Err(ChemistryError::Bracket { index: reader.next });
    }
    if reader.made.atoms.is_empty() {
        return Err(ChemistryError::Empty);
    }
    let mut made = join(reader.made);
    made.rings = rings::rings(made.atoms.len(), &made.bonds)?;
    Ok(made)
}

/// Joins corners without letters that stand on another atom, as where rings meet.
fn join(mut made: Structure) -> Structure {
    let count = made.atoms.len();
    let mut same: Vec<usize> = (0..count).collect();
    let empty = |a: &Atom| a.written.as_ref().is_some_and(Vec::is_empty);
    for at in 1..count {
        let twin = (0..at).find(|other| {
            let (a, b) = (&made.atoms[at], &made.atoms[*other]);
            same[*other] == *other && far(a.at, b.at) < 0.03 && (empty(a) || empty(b))
        });
        if let Some(other) = twin {
            same[at] = other;
            if empty(&made.atoms[other]) {
                made.atoms[other].written = made.atoms[at].written.take();
            }
        }
    }
    let mut number = vec![0; count];
    let mut kept = Vec::new();
    for (at, atom) in std::mem::take(&mut made.atoms).into_iter().enumerate() {
        if same[at] == at {
            number[at] = kept.len();
            kept.push(atom);
        } else {
            number[at] = number[same[at]];
        }
    }
    for hook in kept.iter_mut().filter_map(|a| a.hook.as_mut()) {
        hook.from = number[hook.from];
    }
    for circle in &mut made.circles {
        circle.from = number[circle.from];
    }
    let mut bonds: Vec<Bond> = Vec::new();
    for mut bond in made.bonds {
        bond.ends = bond.ends.map(|e| number[e]);
        let [a, b] = bond.ends;
        let twice = bonds
            .iter_mut()
            .find(|o| o.ends == [a, b] || o.ends == [b, a]);
        match twice {
            // Two rings draw the bond that they share; the stronger one stays.
            Some(other) if bond.order.count() > other.order.count() => *other = bond,
            Some(_) => {}
            None if a != b => bonds.push(bond),
            None => {}
        }
    }
    made.atoms = kept;
    made.bonds = bonds;
    made
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.letters.get(self.next).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        let there = self.peek() == Some(c);
        self.next += usize::from(there);
        there
    }

    fn blanks(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.next += 1;
        }
    }

    /// Reads up to the end of the text or of the branch.
    fn molecule(
        &mut self,
        mut place: Place,
        mut usual: Usual,
        mut round: Option<Round>,
        depth: usize,
    ) -> Result<(), ChemistryError> {
        if depth > MAX_DEPTH {
            return Err(ChemistryError::TooLarge { limit: "levels" });
        }
        self.blanks();
        if self.peek() == Some('[') {
            let (angle, length, pieces, _) = self.options()?;
            if let Some(angle) = angle {
                usual.angle = turned(angle, place.before);
                place.before = usual.angle;
            }
            usual.length = length.unwrap_or(usual.length);
            usual.pieces = pieces;
        }
        if place.atom.is_none() && self.peek().is_none_or(|c| "-=~<>*(?".contains(c)) {
            place.atom = Some(self.add(Vec::new(), [0.0; 2], None)?);
        }
        while let Some(c) = self.peek() {
            match c {
                ')' => return Ok(()),
                c if c.is_whitespace() => self.next += 1,
                '(' => {
                    self.branch(place, usual, round, depth)?;
                }
                '*' => {
                    let atom = place
                        .atom
                        .ok_or(ChemistryError::Character { index: self.next })?;
                    self.ring(atom, place, usual, round, depth)?;
                }
                '-' | '=' | '~' | '<' | '>' => {
                    let from = place
                        .atom
                        .ok_or(ChemistryError::Character { index: self.next })?;
                    let stroke = self.stroke()?;
                    let angle = match &mut round {
                        Some(round) => {
                            let step = 360.0 / round.count as f32;
                            let extra = if round.done == 0 { round.start } else { 0.0 };
                            round.done += 1;
                            place.before + step + extra
                        }
                        None => stroke
                            .angle
                            .map_or(usual.angle, |a| turned(a, place.before)),
                    };
                    let angle = angle.rem_euclid(360.0);
                    place.atom = Some(self.bond(from, &stroke, angle, usual, round)?);
                    place.before = angle;
                    place.begun = true;
                }
                '?' => {
                    let atom = place
                        .atom
                        .ok_or(ChemistryError::Character { index: self.next })?;
                    self.hook(atom)?;
                }
                // Named parts and the movements of electrons need more than a drawing.
                '!' | '@' | '#' => {
                    return Err(ChemistryError::Unsupported { index: self.next });
                }
                _ => {
                    let pieces = self.label()?;
                    if place.atom.is_some() {
                        // The letters of an atom stand directly behind its bond.
                        return Err(ChemistryError::Character { index: self.next });
                    }
                    place.atom = Some(self.add(pieces, [0.0; 2], None)?);
                }
            }
        }
        Ok(())
    }

    fn branch(
        &mut self,
        place: Place,
        mut usual: Usual,
        round: Option<Round>,
        depth: usize,
    ) -> Result<(), ChemistryError> {
        let index = self.next;
        self.next += 1;
        if place.atom.is_none() {
            return Err(ChemistryError::Character { index });
        }
        if let Some(round) = round {
            let half = 180.0 / round.count as f32;
            usual.angle = if round.done == 0 {
                place.before + 180.0 + half
            } else {
                place.before - 90.0 + half
            };
        }
        let inside = if self.peek() == Some('*') {
            round
        } else {
            None
        };
        self.molecule(place, usual, inside, depth + 1)?;
        if self.eat(')') {
            Ok(())
        } else {
            Err(ChemistryError::Bracket { index })
        }
    }

    /// `*6(...)`, or `**6(...)` with a circle inside.
    fn ring(
        &mut self,
        atom: usize,
        place: Place,
        usual: Usual,
        round: Option<Round>,
        depth: usize,
    ) -> Result<(), ChemistryError> {
        self.next += 1;
        let circle = self.eat('*');
        let mut angles = [0.0, 360.0];
        if circle && self.peek() == Some('[') {
            let end = partner(&self.letters, self.next)?;
            let text: String = self.letters[self.next + 1..end].iter().collect();
            let mut parts = text.split(',').map(|p| p.trim().parse::<f32>().ok());
            for angle in &mut angles {
                let given = parts.next().flatten().filter(|v| v.is_finite());
                *angle = given.unwrap_or(*angle).clamp(-720.0, 720.0);
            }
            self.next = end + 1;
        }
        let index = self.next;
        let mut count = 0;
        while let Some(digit) = self.peek().and_then(|c| c.to_digit(10)) {
            count = (count * 10 + digit).min(LARGEST + 1);
            self.next += 1;
        }
        if !(3..=LARGEST).contains(&count) {
            return Err(ChemistryError::Character { index });
        }
        let open = self.next;
        if !self.eat('(') {
            return Err(ChemistryError::Character { index: open });
        }
        let whole = 360.0 / count as f32;
        let start = match round {
            // Beside the bonds of the ring that it hangs on.
            Some(outer) => 360.0 / outer.count as f32 - 180.0,
            None if place.begun => -whole / 2.0 - 90.0,
            None => -90.0,
        };
        let inner = Round {
            count,
            first: atom,
            start,
            done: 0,
        };
        if circle {
            let toward = (place.before + start + whole / 2.0 + 90.0).to_radians();
            let radius = usual.length * 0.5 / (std::f32::consts::PI / count as f32).sin();
            let [x, y] = self.made.atoms[atom].at;
            self.made.circles.push(Circle {
                middle: [x + radius * toward.cos(), y + radius * toward.sin()],
                from: atom,
                radius: radius * 0.62,
                angles,
            });
        }
        let place = Place {
            atom: Some(atom),
            ..place
        };
        self.molecule(place, usual, Some(inner), depth + 1)?;
        if self.eat(')') {
            Ok(())
        } else {
            Err(ChemistryError::Bracket { index: open })
        }
    }

    fn add(
        &mut self,
        pieces: Vec<String>,
        at: [f32; 2],
        hook: Option<Hook>,
    ) -> Result<usize, ChemistryError> {
        if self.made.atoms.len() >= MAX_ATOMS {
            return Err(ChemistryError::TooLarge { limit: "atoms" });
        }
        self.made.atoms.push(Atom {
            written: Some(pieces),
            at,
            hook,
            ..Atom::default()
        });
        Ok(self.made.atoms.len() - 1)
    }

    /// Draws a bond and reads the atom at its end.
    fn bond(
        &mut self,
        from: usize,
        stroke: &Stroke,
        angle: f32,
        usual: Usual,
        round: Option<Round>,
    ) -> Result<usize, ChemistryError> {
        let count = |made: &Structure, a: usize| made.atoms[a].written.as_ref().map_or(0, Vec::len);
        let right = !(90.0..=270.0).contains(&angle);
        let [leaves, arrives] = [0, 1].map(|i| stroke.pieces[i].or(usual.pieces[i]));
        let last = count(&self.made, from).saturating_sub(1);
        let leaves = leaves.unwrap_or(if right { last } else { 0 }).min(last);
        let closes = round.filter(|r| r.done == r.count);
        let to = if let Some(round) = closes {
            // The last bond of a ring leads back to its first atom.
            round.first
        } else {
            let index = self.next;
            let pieces = self.label()?;
            let last = pieces.len().saturating_sub(1);
            let arrives = arrives.unwrap_or(if right { 0 } else { last }).min(last);
            let length = match round {
                Some(_) => usual.length,
                None => stroke.length.unwrap_or(usual.length),
            };
            let [x, y] = self.made.atoms[from].at;
            let way = angle.to_radians();
            let at = [x + length * way.cos(), y + length * way.sin()];
            if at.iter().any(|v| v.abs() > LONGEST * MAX_ATOMS as f32) {
                return Err(ChemistryError::Character { index });
            }
            let hook = Hook {
                from,
                pieces: [leaves, arrives],
            };
            self.add(pieces, at, Some(hook))?
        };
        let last = count(&self.made, to).saturating_sub(1);
        let arrives = match self.made.atoms[to].hook.filter(|_| closes.is_none()) {
            Some(hook) => hook.pieces[1],
            None => arrives.unwrap_or(if right { 0 } else { last }).min(last),
        };
        let mut bond = Bond {
            ends: [from, to],
            pieces: [Some(leaves), Some(arrives)],
            order: stroke.order,
            look: stroke.look,
            side: match (round, stroke.side) {
                (Some(_), Side::Middle) => Side::Free,
                (_, side) => side,
            },
        };
        if stroke.back {
            bond.ends.swap(0, 1);
            bond.pieces.swap(0, 1);
        }
        self.made.bonds.push(bond);
        Ok(to)
    }

    /// The sign of a bond and its options.
    fn stroke(&mut self) -> Result<Stroke, ChemistryError> {
        let sign = self.peek().unwrap_or('-');
        self.next += 1;
        let (mut order, mut look, mut side) = (Order::Single, Look::Plain, Side::Middle);
        match sign {
            '=' => {
                order = Order::Double;
                if self.eat('^') {
                    side = Side::Left;
                } else if self.eat('_') {
                    side = Side::Right;
                }
            }
            '~' => order = Order::Triple,
            '<' | '>' => {
                look = if self.eat(':') {
                    Look::Hashed
                } else if self.eat('|') {
                    Look::Hollow
                } else {
                    Look::Wedge
                };
            }
            _ => {}
        }
        let mut stroke = Stroke {
            order,
            look,
            side,
            back: sign == '>',
            angle: None,
            length: None,
            pieces: [None; 2],
        };
        if self.peek() == Some('[') {
            let (angle, length, pieces, style) = self.options()?;
            stroke.angle = angle;
            stroke.length = length;
            stroke.pieces = pieces;
            if style.contains("dash") || style.contains("dotted") {
                stroke.look = Look::Dashed;
            } else if style.contains("wav") || style.contains("snake") {
                stroke.look = Look::Wavy;
            }
        }
        Ok(stroke)
    }

    /// `[angle, length, first atom, last atom, style]`.
    #[allow(clippy::type_complexity, reason = "the five fields of the notation")]
    fn options(
        &mut self,
    ) -> Result<(Option<Angle>, Option<f32>, [Option<usize>; 2], String), ChemistryError> {
        let open = self.next;
        let end = partner(&self.letters, open)?;
        let text: String = self.letters[open + 1..end].iter().collect();
        self.next = end + 1;
        let wrong = ChemistryError::Character { index: open + 1 };
        let mut fields = text.splitn(5, ',').map(str::trim);
        let mut field = || fields.next().unwrap_or("");
        let angle = field();
        let angle = match angle {
            "" => None,
            text if text.starts_with("::") => {
                Some(Angle::Turn(sum(&text[2..]).ok_or(wrong.clone())?))
            }
            text if text.starts_with(':') => {
                Some(Angle::Fixed(sum(&text[1..]).ok_or(wrong.clone())?))
            }
            text => Some(Angle::Fixed(45.0 * sum(text).ok_or(wrong.clone())?)),
        };
        let length = match field() {
            "" => None,
            text => {
                let value = sum(text).filter(|v| (0.0..=LONGEST).contains(v));
                Some(value.ok_or(wrong.clone())?)
            }
        };
        let mut piece = || match field() {
            "" => Ok(None),
            text => text
                .parse::<usize>()
                .ok()
                .filter(|n| *n > 0)
                .map(|n| Some(n - 1))
                .ok_or(wrong.clone()),
        };
        let pieces = [piece()?, piece()?];
        Ok((angle, length, pieces, field().to_owned()))
    }

    /// `?[name,bond]`: two places with the same name are bound to each other.
    fn hook(&mut self, atom: usize) -> Result<(), ChemistryError> {
        self.next += 1;
        let mut name = String::from("a");
        let mut order = Order::Single;
        if self.peek() == Some('[') {
            let index = self.next;
            let end = partner(&self.letters, index)?;
            let text: String = self.letters[index + 1..end].iter().collect();
            let mut fields = text.split(',').map(str::trim);
            if let Some(given) = fields.next().filter(|n| !n.is_empty()) {
                given.clone_into(&mut name);
            }
            order = match fields.next().unwrap_or("") {
                "" | "1" => Order::Single,
                "2" => Order::Double,
                "3" => Order::Triple,
                _ => return Err(ChemistryError::Unsupported { index }),
            };
            self.next = end + 1;
        }
        if let Some((_, other)) = self.hooks.iter().find(|(n, _)| *n == name) {
            if *other != atom {
                let mut bond = Bond::new(*other, atom, order);
                bond.pieces = [Some(0); 2];
                self.made.bonds.push(bond);
            }
        } else {
            self.hooks.push((name, atom));
        }
        Ok(())
    }

    /// The letters of one place, cut before each capital letter: each piece is an atom.
    fn label(&mut self) -> Result<Vec<String>, ChemistryError> {
        let mut out: Vec<String> = Vec::new();
        let mut start = self.next;
        while let Some(c) = self.peek() {
            match c {
                '{' => {
                    let end = partner(&self.letters, self.next)?;
                    if self.next == start || !self.raised() {
                        self.cut(&mut out, &mut start);
                    }
                    self.next = end + 1;
                }
                '\\' => self.next = super::letters::command(&self.letters, self.next + 1).1,
                '-' | '=' | '~' | '<' | '>' | '(' | ')' | '*' | '?' | '[' | '!' | '@' | '#' => {
                    break;
                }
                '}' => return Err(ChemistryError::Bracket { index: self.next }),
                c => {
                    if c.is_ascii_uppercase() && !self.raised() {
                        self.cut(&mut out, &mut start);
                    }
                    self.next += 1;
                }
            }
        }
        self.cut(&mut out, &mut start);
        for piece in &out {
            // Whether it can be drawn shows now rather than when it is.
            let letters: Vec<char> = piece.chars().collect();
            if runs(&letters, 0, letters.len()).is_err() {
                return Err(ChemistryError::Unsupported { index: start });
            }
        }
        Ok(out)
    }

    /// Whether the character belongs to the sign before it, which raises or lowers it.
    fn raised(&self) -> bool {
        let before = self.next.checked_sub(1).and_then(|i| self.letters.get(i));
        matches!(before, Some('_' | '^'))
    }

    fn cut(&self, out: &mut Vec<String>, start: &mut usize) {
        let piece: String = self.letters[*start..self.next].iter().collect();
        if !piece.trim().is_empty() {
            out.push(piece.trim().to_owned());
        }
        *start = self.next;
    }
}

fn turned(angle: Angle, before: f32) -> f32 {
    match angle {
        Angle::Fixed(angle) => angle,
        Angle::Turn(angle) => before + angle,
    }
}

/// A number, or a sum such as `180-30`.
fn sum(text: &str) -> Option<f32> {
    let mut total = 0.0;
    let mut part = String::new();
    let mut parts = Vec::new();
    for c in text.chars().filter(|c| !c.is_whitespace()) {
        if matches!(c, '+' | '-') && !part.is_empty() && !matches!(&*part, "+" | "-") {
            parts.push(std::mem::take(&mut part));
        }
        if c == '-' && part == "-" {
            part.clear();
        } else {
            part.push(c);
        }
    }
    parts.push(part);
    for part in parts {
        total += part.parse::<f32>().ok()?;
    }
    total.is_finite().then_some(total)
}
