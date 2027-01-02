//! Reads compact fonts ("The Compact Font Format Specification", Adobe Technical Note 5176) and
//! draws their letters ("The Type 2 Charstring Format", 5177).

use crate::drawing::{Path, Point, Segment, Transform, transformed};
use std::collections::HashMap;

const NESTED: u32 = 10;
/// The most steps of one letter, and the most numbers at a time.
const MOST_STEPS: u32 = 200_000;
const MOST_NUMBERS: usize = 513;

pub(crate) struct Cff {
    matrix: Transform,
    content: Vec<u8>,
    letters: Vec<Span>,
    shared: Vec<Span>,
    /// The own parts of each group of letters, and to which group a letter belongs.
    own: Vec<Vec<Span>>,
    groups: Vec<u8>,
    /// Whether the letters have numbers instead of names.
    pub numbered: bool,
    /// The place of a letter by its number, or by the number of its name.
    places: HashMap<u16, u16>,
    names: HashMap<String, u16>,
    /// The place of a letter by its code.
    pub codes: HashMap<u8, u16>,
}

type Span = (usize, usize);

fn number(content: &[u8], at: usize, size: usize) -> Option<usize> {
    let bytes = content.get(at..at.checked_add(size)?)?;
    Some(bytes.iter().fold(0, |n, b| n << 8 | usize::from(*b)))
}

/// A list of pieces, and where it ends.
fn index(content: &[u8], at: usize) -> Option<(Vec<Span>, usize)> {
    let count = number(content, at, 2)?;
    if count == 0 {
        return Some((Vec::new(), at + 2));
    }
    let size = usize::from(*content.get(at + 2)?);
    if !(1..=4).contains(&size) {
        return None;
    }
    let base = at + 2 + (count + 1) * size;
    let place = |i: usize| Some(base + number(content, at + 3 + i * size, size)?);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let (from, to) = (place(i)?, place(i + 1)?);
        if from > to || to > content.len() {
            return None;
        }
        out.push((from, to));
    }
    Some((out, place(count)?))
}

/// The entries of a dictionary: commands with the numbers before them, those of two bytes from
/// 1200 on.
fn entries(data: &[u8]) -> HashMap<u32, Vec<f64>> {
    let mut out = HashMap::new();
    let mut args = Vec::new();
    let mut at = 0;
    while let Some(b) = data.get(at).copied() {
        at += 1;
        let next = |i: usize| i32::from(data.get(i).copied().unwrap_or(0));
        match b {
            12 => {
                let code = 1200 + u32::try_from(next(at)).unwrap_or(0);
                at += 1;
                out.insert(code, std::mem::take(&mut args));
            }
            0..=21 => {
                out.insert(u32::from(b), std::mem::take(&mut args));
            }
            28 => {
                let n = (next(at) << 8 | next(at + 1)) << 16 >> 16;
                args.push(f64::from(n));
                at += 2;
            }
            29 => {
                let n = (0..4).fold(0, |n, i| n << 8 | next(at + i));
                args.push(f64::from(n));
                at += 4;
            }
            30 => {
                let mut text = String::new();
                'number: while let Some(b) = data.get(at).copied() {
                    at += 1;
                    for half in [b >> 4, b & 15] {
                        match half {
                            0..=9 => text.push(char::from(b'0' + half)),
                            10 => text.push('.'),
                            11 => text.push('E'),
                            12 => text.push_str("E-"),
                            14 => text.push('-'),
                            _ => break 'number,
                        }
                    }
                }
                args.push(text.parse().unwrap_or(0.0));
            }
            32..=246 => args.push(f64::from(i32::from(b) - 139)),
            247..=250 => {
                args.push(f64::from((i32::from(b) - 247) * 256 + next(at) + 108));
                at += 1;
            }
            251..=254 => {
                args.push(f64::from(-(i32::from(b) - 251) * 256 - next(at) - 108));
                at += 1;
            }
            _ => {}
        }
        if args.len() > MOST_NUMBERS {
            break;
        }
    }
    out
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "casts of numbers that are too large give the largest one"
)]
fn place(entries: &HashMap<u32, Vec<f64>>, code: u32, which: usize) -> Option<usize> {
    let n = *entries.get(&code)?.get(which)?;
    (n > 0.0).then_some(n as usize)
}

fn matrix(entries: &HashMap<u32, Vec<f64>>) -> Option<Transform> {
    let numbers = entries.get(&1207)?.clone();
    Some(Transform(numbers.try_into().ok()?))
}

/// The own parts of the letters that a dictionary names.
fn own(content: &[u8], entries: &HashMap<u32, Vec<f64>>) -> Vec<Span> {
    let read = || {
        let (size, at) = (place(entries, 18, 0)?, place(entries, 18, 1)?);
        let private = content.get(at..at.checked_add(size)?)?;
        let parts = place(&self::entries(private), 19, 0)?;
        Some(index(content, at + parts)?.0)
    };
    read().unwrap_or_default()
}

impl Cff {
    pub fn read(content: &[u8]) -> Option<Cff> {
        let content = open_type(content).unwrap_or(content);
        let (_, at) = index(content, usize::from(*content.get(2)?))?;
        let (tops, at) = index(content, at)?;
        let (strings, at) = index(content, at)?;
        let (shared, _) = index(content, at)?;
        let (from, to) = *tops.first()?;
        let top = entries(&content[from..to]);
        let (letters, _) = index(content, place(&top, 17, 0)?)?;
        let numbered = top.contains_key(&1230);
        let mut font = Cff {
            matrix: matrix(&top).unwrap_or(Transform([0.001, 0.0, 0.0, 0.001, 0.0, 0.0])),
            content: content.to_vec(),
            shared,
            own: Vec::new(),
            groups: Vec::new(),
            numbered,
            places: HashMap::new(),
            names: HashMap::new(),
            codes: HashMap::new(),
            letters,
        };
        if numbered {
            font.read_groups(&top)?;
        } else {
            font.own.push(own(content, &top));
        }
        let signs = font.charset(place(&top, 15, 0));
        for (i, sign) in (0_u16..).zip(&signs) {
            font.places.entry(*sign).or_insert(i);
            if !numbered {
                let name = name_of(*sign, content, &strings);
                font.names.entry(name).or_insert(i);
            }
        }
        if !numbered {
            font.read_codes(place(&top, 16, 0), &signs);
        }
        Some(font)
    }

    fn read_groups(&mut self, top: &HashMap<u32, Vec<f64>>) -> Option<()> {
        let content = &self.content;
        let (fonts, _) = index(content, place(top, 1236, 0)?)?;
        for (from, to) in fonts.iter().take(256) {
            let entries = entries(&content[*from..*to]);
            self.own.push(own(content, &entries));
            if let Some(m) = matrix(&entries) {
                // The matrix stands in the groups, at the top, or in both.
                let whole = matrix(top).unwrap_or(Transform::SAME);
                self.matrix = m.then(&whole);
            }
        }
        let count = self.letters.len();
        let at = place(top, 1237, 0)?;
        self.groups = vec![0; count];
        if content.get(at) == Some(&0) {
            let given = content.get(at + 1..at + 1 + count)?;
            self.groups.copy_from_slice(given);
        } else {
            let ranges = number(content, at + 1, 2)?;
            for i in 0..ranges {
                let at = at + 3 + 3 * i;
                let (from, to) = (number(content, at, 2)?, number(content, at + 3, 2)?);
                let group = *content.get(at + 2)?;
                if let Some(groups) = self.groups.get_mut(from..to.min(count)) {
                    groups.fill(group);
                }
            }
        }
        Some(())
    }

    /// The number of each letter, or of its name.
    fn charset(&self, at: Option<usize>) -> Vec<u16> {
        let count = self.letters.len().min(65_535);
        let mut out = vec![0];
        // The lists with the numbers 1 and 2 are for fonts with few letters for experts.
        let Some(at) = at.filter(|at| *at > 2) else {
            return (0..u16::try_from(count).unwrap_or(u16::MAX)).collect();
        };
        let read = |at, size| number(&self.content, at, size);
        let kind = self.content.get(at).copied();
        let mut at = at + 1;
        while out.len() < count {
            let Some(first) = read(at, 2) else { break };
            at += 2;
            let more = match kind {
                Some(0) => Some(0),
                Some(1) => read(at, 1),
                _ => read(at, 2),
            };
            at += usize::from(kind.unwrap_or(0).min(2));
            let Some(more) = more else { break };
            let signs = (first..=first + more).take(count - out.len());
            out.extend(signs.map(|n| u16::try_from(n).unwrap_or(0)));
        }
        out
    }

    fn read_codes(&mut self, at: Option<usize>, signs: &[u16]) {
        let Some(at) = at.filter(|at| *at > 1) else {
            for (code, name) in (0_u8..=255).zip(crate::type1::standard_encoding()) {
                if let Some(i) = name.and_then(|n| self.names.get(&n)) {
                    self.codes.insert(code, *i);
                }
            }
            return;
        };
        let byte = |at: usize| self.content.get(at).copied();
        let Some((kind, count)) = byte(at).zip(byte(at + 1)) else {
            return;
        };
        let mut codes = HashMap::new();
        let mut letter = 1_u16;
        let mut end = at + 2;
        for _ in 0..count {
            let Some(first) = byte(end) else { break };
            end += 1;
            let mut more = 0;
            if kind & 127 == 1 {
                more = byte(end).unwrap_or(0);
                end += 1;
            }
            for code in first..=first.saturating_add(more) {
                codes.insert(code, letter);
                letter = letter.saturating_add(1);
            }
        }
        if kind & 128 != 0 {
            for i in 0..usize::from(byte(end).unwrap_or(0)) {
                let at = end + 1 + 3 * i;
                if let (Some(code), Some(sign)) = (byte(at), number(&self.content, at + 1, 2))
                    && let Some(letter) = signs.iter().position(|s| usize::from(*s) == sign)
                {
                    codes.insert(code, u16::try_from(letter).unwrap_or(0));
                }
            }
        }
        self.codes = codes;
    }

    pub fn by_name(&self, name: &str) -> Option<u16> {
        self.names.get(name).copied()
    }

    /// The letter with a number of its own, in a font whose letters have numbers.
    pub fn by_number(&self, number: u16) -> Option<u16> {
        if self.numbered {
            self.places.get(&number).copied()
        } else {
            Some(number)
        }
    }

    /// The outline of a letter with the size 1.
    pub fn outline(&self, letter: u16) -> Option<Path> {
        let (from, to) = *self.letters.get(usize::from(letter))?;
        let group = self.groups.get(usize::from(letter)).copied().unwrap_or(0);
        let none = Vec::new();
        let mut drawer = Drawer {
            font: self,
            own: self.own.get(usize::from(group)).unwrap_or(&none),
            path: Vec::new(),
            at: [0.0; 2],
            stack: Vec::new(),
            kept: [0.0; 32],
            hints: 0,
            wide: false,
            open: false,
            steps: 0,
        };
        drawer.run(&self.content[from..to], 0);
        drawer.close();
        Some(transformed(&drawer.path, &self.matrix))
    }
}

/// The compact font within an OpenType file.
fn open_type(content: &[u8]) -> Option<&[u8]> {
    content.starts_with(b"OTTO").then_some(())?;
    crate::truetype::table(content, b"CFF ")
}

/// Carries out the program of a letter.
struct Drawer<'a> {
    font: &'a Cff,
    own: &'a [Span],
    path: Path,
    at: Point,
    stack: Vec<f64>,
    kept: [f64; 32],
    hints: usize,
    /// The first command may have the width of the letter in front.
    wide: bool,
    open: bool,
    steps: u32,
}

impl Drawer<'_> {
    fn close(&mut self) {
        if self.open {
            self.path.push(Segment::Close);
            self.open = false;
        }
    }

    fn go(&mut self, x: f64, y: f64) {
        self.close();
        self.at = [self.at[0] + x, self.at[1] + y];
        self.path.push(Segment::Move(self.at));
    }

    fn line(&mut self, x: f64, y: f64) {
        self.at = [self.at[0] + x, self.at[1] + y];
        self.path.push(Segment::Line(self.at));
        self.open = true;
    }

    fn curve(&mut self, d: [f64; 6]) {
        let a = [self.at[0] + d[0], self.at[1] + d[1]];
        let b = [a[0] + d[2], a[1] + d[3]];
        self.at = [b[0] + d[4], b[1] + d[5]];
        self.path.push(Segment::Curve(a, b, self.at));
        self.open = true;
    }

    /// Takes the width away that may stand before the numbers of the first command.
    fn without_width(&mut self, has_width: bool) {
        if !self.wide {
            self.wide = true;
            if has_width && !self.stack.is_empty() {
                self.stack.remove(0);
            }
        }
    }

    fn take_hints(&mut self) {
        self.without_width(self.stack.len() % 2 == 1);
        self.hints += self.stack.len() / 2;
        self.stack.clear();
    }

    fn call(&mut self, parts: &[Span], deep: u32) -> Option<()> {
        let base = match parts.len() {
            0..1240 => 107.0,
            1240..33_900 => 1131.0,
            _ => 32_768.0,
        };
        let n = self.stack.pop()? + base;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is compared first"
        )]
        let part = (n >= 0.0).then(|| parts.get(n as usize)).flatten();
        let (from, to) = *part?;
        if deep >= NESTED {
            return None;
        }
        let font = self.font;
        self.run(&font.content[from..to], deep + 1)
    }

    /// Nothing once the letter is finished.
    fn run(&mut self, program: &[u8], deep: u32) -> Option<()> {
        let mut at = 0;
        while let Some(b) = program.get(at).copied() {
            at += 1;
            self.steps += 1;
            if self.steps > MOST_STEPS || self.stack.len() > MOST_NUMBERS {
                return None;
            }
            let next = |i: usize| i32::from(program.get(i).copied().unwrap_or(0));
            let number = match b {
                32..=246 => f64::from(i32::from(b) - 139),
                247..=250 => {
                    at += 1;
                    f64::from((i32::from(b) - 247) * 256 + next(at - 1) + 108)
                }
                251..=254 => {
                    at += 1;
                    f64::from(-(i32::from(b) - 251) * 256 - next(at - 1) - 108)
                }
                28 => {
                    at += 2;
                    f64::from((next(at - 2) << 8 | next(at - 1)) << 16 >> 16)
                }
                255 => {
                    at += 4;
                    f64::from((1..5).rev().fold(0, |n, i| n << 8 | next(at - i))) / 65_536.0
                }
                10 => {
                    self.call(self.own, deep)?;
                    continue;
                }
                29 => {
                    let font = self.font;
                    self.call(&font.shared, deep)?;
                    continue;
                }
                11 => return Some(()),
                19 | 20 => {
                    self.take_hints();
                    at += self.hints.div_ceil(8);
                    continue;
                }
                12 => {
                    at += 1;
                    self.more(next(at - 1))?;
                    continue;
                }
                _ => {
                    self.command(b)?;
                    self.stack.clear();
                    continue;
                }
            };
            self.stack.push(number);
        }
        Some(())
    }

    fn command(&mut self, code: u8) -> Option<()> {
        match code {
            1 | 3 | 18 | 23 => self.take_hints(),
            14 => {
                let count = self.stack.len();
                self.without_width(count == 1 || count == 5);
                if let [x, y, base, accent] = self.stack[..] {
                    self.accented([x, y], [base, accent]);
                }
                return None;
            }
            21 => {
                self.without_width(self.stack.len() > 2);
                let [x, y] = self.stack[..].first_chunk::<2>().copied()?;
                self.go(x, y);
            }
            22 | 4 => {
                self.without_width(self.stack.len() > 1);
                let n = *self.stack.first()?;
                if code == 22 {
                    self.go(n, 0.0);
                } else {
                    self.go(0.0, n);
                }
            }
            _ => {
                let stack = std::mem::take(&mut self.stack);
                self.lines_and_curves(code, &stack);
            }
        }
        Some(())
    }

    fn curves(&mut self, list: &[f64]) {
        for c in list.as_chunks::<6>().0 {
            self.curve([c[0], c[1], c[2], c[3], c[4], c[5]]);
        }
    }

    fn lines(&mut self, list: &[f64]) {
        for l in list.as_chunks::<2>().0 {
            self.line(l[0], l[1]);
        }
    }

    fn lines_and_curves(&mut self, code: u8, s: &[f64]) {
        match code {
            5 => self.lines(s),
            6 | 7 => {
                for (i, n) in s.iter().enumerate() {
                    if (i % 2 == 0) == (code == 6) {
                        self.line(*n, 0.0);
                    } else {
                        self.line(0.0, *n);
                    }
                }
            }
            8 => self.curves(s),
            24 if s.len() > 2 => {
                let (curves, line) = s.split_at(s.len() - 2);
                self.curves(curves);
                self.lines(line);
            }
            25 if s.len() > 6 => {
                let (lines, curve) = s.split_at(s.len() - 6);
                self.lines(lines);
                self.curves(curve);
            }
            26 | 27 => {
                let (mut side, rest) = s.split_at(s.len() % 4);
                for c in rest.as_chunks::<4>().0 {
                    let more = side.first().copied().unwrap_or(0.0);
                    side = &[];
                    self.curve(if code == 26 {
                        [more, c[0], c[1], c[2], 0.0, c[3]]
                    } else {
                        [c[0], more, c[1], c[2], c[3], 0.0]
                    });
                }
            }
            30 | 31 => {
                let mut flat = code == 31;
                let count = s.len() / 4;
                for (i, c) in s.as_chunks::<4>().0.iter().take(count).enumerate() {
                    let last = if i + 1 == count && s.len() % 4 == 1 {
                        s[s.len() - 1]
                    } else {
                        0.0
                    };
                    self.curve(if flat {
                        [c[0], 0.0, c[1], c[2], last, c[3]]
                    } else {
                        [0.0, c[0], c[1], c[2], c[3], last]
                    });
                    flat = !flat;
                }
            }
            _ => {}
        }
    }

    /// The commands of two bytes: flat curves and sums.
    fn more(&mut self, code: i32) -> Option<()> {
        let s = self.stack.clone();
        match code {
            34 => {
                let [a, b, c, d, e, f, g] = *s.first_chunk::<7>()?;
                self.curve([a, 0.0, b, c, d, 0.0]);
                self.curve([e, 0.0, f, -c, g, 0.0]);
            }
            35 => self.curves(s.first_chunk::<12>()?),
            36 => {
                let [a, b, c, d, e, f, g, h, i] = *s.first_chunk::<9>()?;
                self.curve([a, b, c, d, e, 0.0]);
                self.curve([f, 0.0, g, h, i, -(b + d + h)]);
            }
            37 => {
                let c = *s.first_chunk::<11>()?;
                let sum = |k: usize| (0..5).map(|i| c[2 * i + k]).sum::<f64>();
                let (x, y) = (sum(0), sum(1));
                let end = if x.abs() > y.abs() {
                    [c[10], -y]
                } else {
                    [-x, c[10]]
                };
                self.curves(&c[..6]);
                self.curve([c[6], c[7], c[8], c[9], end[0], end[1]]);
            }
            _ => return self.sum(code),
        }
        self.stack.clear();
        Some(())
    }

    fn sum(&mut self, code: i32) -> Option<()> {
        let truth = |b: bool| if b { 1.0 } else { 0.0 };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a cast gives the nearest number"
        )]
        let whole = |n: f64| n as usize;
        let b = self.stack.pop();
        match code {
            // Chance: always the same, so that a letter looks the same each time.
            23 => {
                self.stack.extend(b);
                self.stack.push(0.5);
            }
            9 => self.stack.push(b?.abs()),
            14 => self.stack.push(-b?),
            26 => self.stack.push(b?.max(0.0).sqrt()),
            5 => self.stack.push(truth(b? == 0.0)),
            18 => {}
            27 => self.stack.extend([b?, b?]),
            21 => {
                let n = self.kept.get(whole(b?)).copied();
                self.stack.push(n.unwrap_or(0.0));
            }
            20 => {
                let n = self.stack.pop()?;
                if let Some(place) = self.kept.get_mut(whole(b?)) {
                    *place = n;
                }
            }
            22 => {
                let (v, t) = (self.stack.pop()?, self.stack.pop()?);
                let s = self.stack.pop()?;
                self.stack.push(if v <= b? { s } else { t });
            }
            29 => {
                let at = self.stack.len().checked_sub(whole(b?) + 1)?;
                self.stack.push(self.stack[at]);
            }
            30 => {
                let n = whole(self.stack.pop()?);
                let from = self.stack.len().checked_sub(n)?;
                if n > 0 {
                    let by = whole(b?.rem_euclid(n as f64)).min(n);
                    self.stack[from..].rotate_right(by);
                }
            }
            _ => {
                let (a, b) = (self.stack.pop()?, b?);
                match code {
                    3 => self.stack.push(truth(a != 0.0 && b != 0.0)),
                    4 => self.stack.push(truth(a != 0.0 || b != 0.0)),
                    10 => self.stack.push(a + b),
                    11 => self.stack.push(a - b),
                    12 => self.stack.push(if b == 0.0 { 0.0 } else { a / b }),
                    15 => self.stack.push(truth(a == b)),
                    24 => self.stack.push(a * b),
                    28 => self.stack.extend([b, a]),
                    _ => self.stack.clear(),
                }
            }
        }
        Some(())
    }

    /// A letter with an accent, both by their numbers in the standard encoding.
    fn accented(&mut self, [x, y]: Point, parts: [f64; 2]) {
        let names = crate::type1::standard_encoding();
        let font = self.font;
        for (part, by) in parts.into_iter().zip([[0.0, 0.0], [x, y]]) {
            let name = names.iter().enumerate().find(|(i, _)| *i as f64 == part);
            let letter = name.and_then(|(_, n)| font.by_name(n.as_ref()?));
            let Some((from, to)) = letter.and_then(|l| font.letters.get(usize::from(l))) else {
                continue;
            };
            self.close();
            self.stack.clear();
            self.at = by;
            (self.hints, self.wide) = (0, false);
            // Such a letter does not consist of parts again.
            self.run(&font.content[*from..*to], NESTED - 2);
        }
    }
}

/// The name with a number: the first ones are the same for all fonts.
fn name_of(sign: u16, content: &[u8], strings: &[Span]) -> String {
    let sign = usize::from(sign);
    if let Some(name) = STANDARD.split_ascii_whitespace().nth(sign) {
        return name.to_string();
    }
    let text = strings
        .get(sign - 391)
        .and_then(|(a, b)| content.get(*a..*b));
    String::from_utf8_lossy(text.unwrap_or_default()).into_owned()
}

/// The 391 names that need not stand in a font.
const STANDARD: &str = ".notdef space exclam quotedbl numbersign dollar percent ampersand \
quoteright parenleft parenright asterisk plus comma hyphen period slash zero one two three four \
five six seven eight nine colon semicolon less equal greater question at A B C D E F G H I J K L \
M N O P Q R S T U V W X Y Z bracketleft backslash bracketright asciicircum underscore quoteleft a \
b c d e f g h i j k l m n o p q r s t u v w x y z braceleft bar braceright asciitilde exclamdown \
cent sterling fraction yen florin section currency quotesingle quotedblleft guillemotleft \
guilsinglleft guilsinglright fi fl endash dagger daggerdbl periodcentered paragraph bullet \
quotesinglbase quotedblbase quotedblright guillemotright ellipsis perthousand questiondown grave \
acute circumflex tilde macron breve dotaccent dieresis ring cedilla hungarumlaut ogonek caron \
emdash AE ordfeminine Lslash Oslash OE ordmasculine ae dotlessi lslash oslash oe germandbls \
onesuperior logicalnot mu trademark Eth onehalf plusminus Thorn onequarter divide brokenbar degree \
thorn threequarters twosuperior registered minus eth multiply threesuperior copyright Aacute \
Acircumflex Adieresis Agrave Aring Atilde Ccedilla Eacute Ecircumflex Edieresis Egrave Iacute \
Icircumflex Idieresis Igrave Ntilde Oacute Ocircumflex Odieresis Ograve Otilde Scaron Uacute \
Ucircumflex Udieresis Ugrave Yacute Ydieresis Zcaron aacute acircumflex adieresis agrave aring \
atilde ccedilla eacute ecircumflex edieresis egrave iacute icircumflex idieresis igrave ntilde \
oacute ocircumflex odieresis ograve otilde scaron uacute ucircumflex udieresis ugrave yacute \
ydieresis zcaron exclamsmall Hungarumlautsmall dollaroldstyle dollarsuperior ampersandsmall \
Acutesmall parenleftsuperior parenrightsuperior twodotenleader onedotenleader zerooldstyle \
oneoldstyle twooldstyle threeoldstyle fouroldstyle fiveoldstyle sixoldstyle sevenoldstyle \
eightoldstyle nineoldstyle commasuperior threequartersemdash periodsuperior questionsmall \
asuperior bsuperior centsuperior dsuperior esuperior isuperior lsuperior msuperior nsuperior \
osuperior rsuperior ssuperior tsuperior ff ffi ffl parenleftinferior parenrightinferior \
Circumflexsmall hyphensuperior Gravesmall Asmall Bsmall Csmall Dsmall Esmall Fsmall Gsmall Hsmall \
Ismall Jsmall Ksmall Lsmall Msmall Nsmall Osmall Psmall Qsmall Rsmall Ssmall Tsmall Usmall Vsmall \
Wsmall Xsmall Ysmall Zsmall colonmonetary onefitted rupiah Tildesmall exclamdownsmall \
centoldstyle Lslashsmall Scaronsmall Zcaronsmall Dieresissmall Brevesmall Caronsmall \
Dotaccentsmall Macronsmall figuredash hypheninferior Ogoneksmall Ringsmall Cedillasmall \
questiondownsmall oneeighth threeeighths fiveeighths seveneighths onethird twothirds zerosuperior \
foursuperior fivesuperior sixsuperior sevensuperior eightsuperior ninesuperior zeroinferior \
oneinferior twoinferior threeinferior fourinferior fiveinferior sixinferior seveninferior \
eightinferior nineinferior centinferior dollarinferior periodinferior commainferior Agravesmall \
Aacutesmall Acircumflexsmall Atildesmall Adieresissmall Aringsmall AEsmall Ccedillasmall \
Egravesmall Eacutesmall Ecircumflexsmall Edieresissmall Igravesmall Iacutesmall Icircumflexsmall \
Idieresissmall Ethsmall Ntildesmall Ogravesmall Oacutesmall Ocircumflexsmall Otildesmall \
Odieresissmall OEsmall Oslashsmall Ugravesmall Uacutesmall Ucircumflexsmall Udieresissmall \
Yacutesmall Thornsmall Ydieresissmall 001.000 001.001 001.002 001.003 Black Bold Book Light \
Medium Regular Roman Semibold";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_known_names_are_complete() {
        assert_eq!(STANDARD.split_ascii_whitespace().count(), 391);
        assert_eq!(name_of(34, b"", &[]), "A");
        assert_eq!(name_of(228, b"", &[]), "zcaron");
        assert_eq!(name_of(390, b"", &[]), "Semibold");
    }
}
