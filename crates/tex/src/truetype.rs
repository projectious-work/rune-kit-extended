//! Reads TrueType fonts after the OpenType specification, as far as letters need it.

use crate::drawing::{Path, Point, Segment};
use std::collections::HashMap;

const NESTED: u32 = 6;
/// The most parts of one letter, and the most points.
const MOST_PARTS: usize = 64;
const MOST_POINTS: usize = 20_000;

pub(crate) struct TrueType {
    content: Vec<u8>,
    /// The units of the size 1.
    units: f64,
    long: bool,
    /// The lists from signs to letters, with the system that they are for.
    lists: Vec<((u16, u16), HashMap<u32, u16>)>,
    names: HashMap<String, u16>,
}

fn short(content: &[u8], at: usize) -> Option<u16> {
    let bytes = content.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

fn signed(content: &[u8], at: usize) -> Option<i16> {
    short(content, at).map(u16::cast_signed)
}

fn long(content: &[u8], at: usize) -> Option<usize> {
    let bytes = content.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_be_bytes(bytes.try_into().ok()?)).ok()
}

/// A part of the file by its name.
pub(crate) fn table<'a>(content: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    let base = if content.starts_with(b"ttcf") {
        long(content, 12)?
    } else {
        0
    };
    let count = usize::from(short(content, base + 4)?);
    let entry = (0..count)
        .map(|i| base + 12 + 16 * i)
        .find(|at| content.get(*at..*at + 4) == Some(name))?;
    let (from, size) = (long(content, entry + 8)?, long(content, entry + 12)?);
    content.get(from..from.saturating_add(size).min(content.len()))
}

fn list(data: &[u8]) -> Option<HashMap<u32, u16>> {
    let mut out = HashMap::new();
    let mut put = |sign: u32, letter: u16| {
        if letter != 0 {
            out.insert(sign, letter);
        }
    };
    match short(data, 0)? {
        0 => {
            for (sign, letter) in (0..256).zip(data.get(6..)?) {
                put(sign, u16::from(*letter));
            }
        }
        4 => {
            let count = usize::from(short(data, 6)? / 2);
            for i in 0..count {
                let end = short(data, 14 + 2 * i)?;
                let start = short(data, 16 + 2 * (count + i))?;
                let by = short(data, 16 + 2 * (2 * count + i))?;
                let place = 16 + 2 * (3 * count + i);
                let offset = usize::from(short(data, place)?);
                for sign in start..=end {
                    if sign == u16::MAX {
                        break;
                    }
                    let letter = if offset == 0 {
                        sign.wrapping_add(by)
                    } else {
                        let at = place + offset + 2 * usize::from(sign - start);
                        match short(data, at) {
                            None | Some(0) => 0,
                            Some(n) => n.wrapping_add(by),
                        }
                    };
                    put(u32::from(sign), letter);
                }
            }
        }
        6 => {
            let (first, count) = (short(data, 6)?, short(data, 8)?);
            for i in 0..count {
                let letter = short(data, 10 + 2 * usize::from(i))?;
                put(u32::from(first) + u32::from(i), letter);
            }
        }
        12 => {
            for i in 0..long(data, 12)?.min(70_000) {
                let at = 16 + 12 * i;
                let (from, to) = (long(data, at)?, long(data, at + 4)?);
                let first = long(data, at + 8)?;
                for n in 0..=to.checked_sub(from)?.min(65_535) {
                    let letter = u16::try_from(first + n).unwrap_or(0);
                    put(u32::try_from(from + n).ok()?, letter);
                }
            }
        }
        _ => {}
    }
    Some(out)
}

/// The names of letters in the part `post`.
fn names(data: &[u8]) -> Option<HashMap<String, u16>> {
    (long(data, 0)? == 0x0002_0000).then_some(())?;
    let count = short(data, 32)?;
    let mut at = 34 + 2 * usize::from(count);
    let mut own = Vec::new();
    while let Some(size) = data.get(at) {
        let end = at + 1 + usize::from(*size);
        let Some(name) = data.get(at + 1..end) else {
            break;
        };
        own.push(String::from_utf8_lossy(name).into_owned());
        at = end;
    }
    let mut out = HashMap::new();
    for i in 0..count {
        let n = usize::from(short(data, 34 + 2 * usize::from(i))?);
        // The first 258 names are known; their letters are found by their signs.
        if let Some(name) = n.checked_sub(258).and_then(|n| own.get(n)) {
            out.entry(name.clone()).or_insert(i);
        }
    }
    Some(out)
}

impl TrueType {
    pub fn read(content: &[u8]) -> Option<TrueType> {
        let head = table(content, b"head")?;
        let units = f64::from(short(head, 18)?);
        let mut lists = Vec::new();
        if let Some(signs) = table(content, b"cmap") {
            for i in 0..usize::from(short(signs, 2).unwrap_or(0)).min(50) {
                let at = 4 + 8 * i;
                let read = || {
                    let system = (short(signs, at)?, short(signs, at + 2)?);
                    Some((system, list(signs.get(long(signs, at + 4)?..)?)?))
                };
                lists.extend(read());
            }
        }
        table(content, b"glyf")?;
        Some(TrueType {
            units: if units > 0.0 { units } else { 1000.0 },
            long: short(head, 50)? != 0,
            lists,
            names: table(content, b"post").and_then(names).unwrap_or_default(),
            content: content.to_vec(),
        })
    }

    fn in_list(&self, system: (u16, u16), sign: u32) -> Option<u16> {
        let list = self.lists.iter().find(|(s, _)| *s == system)?;
        list.1.get(&sign).copied()
    }

    /// The letter for a sign of Unicode.
    pub fn by_sign(&self, sign: char) -> Option<u16> {
        let sign = u32::from(sign);
        [(3, 10), (3, 1), (0, 4), (0, 3), (0, 1), (0, 0)]
            .into_iter()
            .find_map(|system| self.in_list(system, sign))
    }

    pub fn by_name(&self, name: &str) -> Option<u16> {
        self.names.get(name).copied()
    }

    /// The letter for a code of a font with signs of its own.
    pub fn by_code(&self, code: u8) -> Option<u16> {
        let code = u32::from(code);
        let own = [0xF000, 0, 0xF100, 0xF200].into_iter();
        own.map(|base| base + code)
            .find_map(|sign| self.in_list((3, 0), sign))
            .or_else(|| self.in_list((1, 0), code))
            .or_else(|| self.lists.iter().find_map(|(_, l)| l.get(&code)).copied())
    }

    /// The outline of a letter with the size 1.
    pub fn outline(&self, letter: u16) -> Option<Path> {
        let mut parts = Vec::new();
        self.collect(letter, 0, &mut parts)?;
        let mut path = Vec::new();
        for part in &parts {
            draw(part, self.units, &mut path);
        }
        Some(path)
    }

    fn data(&self, letter: u16) -> Option<&[u8]> {
        let places = table(&self.content, b"loca")?;
        let place = |i: usize| {
            if self.long {
                long(places, 4 * i)
            } else {
                short(places, 2 * i).map(|n| 2 * usize::from(n))
            }
        };
        let i = usize::from(letter);
        table(&self.content, b"glyf")?.get(place(i)?..place(i + 1)?)
    }

    /// Collects the closed lines of a letter; each point knows whether the line goes through it.
    fn collect(&self, letter: u16, deep: u32, out: &mut Vec<Vec<(Point, bool)>>) -> Option<()> {
        let data = self.data(letter)?;
        if data.is_empty() || deep > NESTED || out.len() > MOST_POINTS {
            return Some(());
        }
        let count = signed(data, 0)?;
        match usize::try_from(count) {
            Ok(count) => simple(data, count, out),
            Err(_) => self.composed(data, deep, out),
        }
    }

    fn composed(&self, data: &[u8], deep: u32, out: &mut Vec<Vec<(Point, bool)>>) -> Option<()> {
        let mut at = 10;
        for _ in 0..MOST_PARTS {
            let (flags, letter) = (short(data, at)?, short(data, at + 2)?);
            at += 4;
            let (x, y) = if flags & 1 != 0 {
                at += 4;
                (signed(data, at - 4)?, signed(data, at - 2)?)
            } else {
                at += 2;
                let one = |at: usize| Some(i16::from(data.get(at)?.cast_signed()));
                (one(at - 2)?, one(at - 1)?)
            };
            let mut next = || {
                at += 2;
                Some(f64::from(signed(data, at - 2)?) / 16_384.0)
            };
            let [a, b, c, d] = if flags & 8 != 0 {
                let n = next()?;
                [n, 0.0, 0.0, n]
            } else if flags & 0x40 != 0 {
                [next()?, 0.0, 0.0, next()?]
            } else if flags & 0x80 != 0 {
                [next()?, next()?, next()?, next()?]
            } else {
                [1.0, 0.0, 0.0, 1.0]
            };
            // Otherwise two points shall meet, which is rare; they then meet at the origin.
            let (x, y) = if flags & 2 != 0 {
                (f64::from(x), f64::from(y))
            } else {
                (0.0, 0.0)
            };
            let from = out.len();
            self.collect(letter, deep + 1, out);
            for (p, _) in out[from..].iter_mut().flatten() {
                *p = [a * p[0] + c * p[1] + x, b * p[0] + d * p[1] + y];
            }
            if flags & 0x20 == 0 {
                break;
            }
        }
        Some(())
    }
}

fn simple(data: &[u8], count: usize, out: &mut Vec<Vec<(Point, bool)>>) -> Option<()> {
    let ends: Option<Vec<usize>> = (0..count)
        .map(|i| short(data, 10 + 2 * i).map(usize::from))
        .collect();
    let ends = ends?;
    let Some(last) = ends.last() else {
        return Some(());
    };
    let total = last + 1;
    if total > MOST_POINTS {
        return None;
    }
    let mut at = 10 + 2 * count;
    at += 2 + usize::from(short(data, at)?);
    let mut flags: Vec<u8> = Vec::with_capacity(total);
    while flags.len() < total {
        let flag = *data.get(at)?;
        at += 1;
        flags.push(flag);
        if flag & 8 != 0 {
            let again = usize::from(*data.get(at)?);
            at += 1;
            flags.extend(std::iter::repeat_n(flag, again.min(total - flags.len())));
        }
    }
    let mut read = |small: u8, same: u8| -> Option<Vec<f64>> {
        let mut now = 0.0;
        let mut list = Vec::with_capacity(total);
        for flag in &flags {
            if flag & small != 0 {
                let n = f64::from(*data.get(at)?);
                at += 1;
                now += if flag & same != 0 { n } else { -n };
            } else if flag & same == 0 {
                now += f64::from(signed(data, at)?);
                at += 2;
            }
            list.push(now);
        }
        Some(list)
    };
    let (x, y) = (read(2, 16)?, read(4, 32)?);
    let mut from = 0;
    for end in ends {
        if end < from {
            return None;
        }
        let points = (from..=end).map(|i| ([x[i], y[i]], flags[i] & 1 != 0));
        out.push(points.collect());
        from = end + 1;
    }
    Some(())
}

/// Draws a closed line whose curves have one point that pulls them.
fn draw(points: &[(Point, bool)], units: f64, path: &mut Path) {
    let count = points.len();
    if count < 2 {
        return;
    }
    let small = |p: Point| [p[0] / units, p[1] / units];
    let middle = |a: Point, b: Point| [f64::midpoint(a[0], b[0]), f64::midpoint(a[1], b[1])];
    // Begins at a point of the line, or halfway between two that are beside it.
    let first = points.iter().position(|p| p.1);
    let (start, from) = match first {
        Some(i) => (points[i].0, i + 1),
        None => (middle(points[count - 1].0, points[0].0), 0),
    };
    let steps = if first.is_some() { count - 1 } else { count };
    path.push(Segment::Move(small(start)));
    let mut now = start;
    let mut pull: Option<Point> = None;
    let mut go = |now: &mut Point, pull: Option<Point>, to: Point| {
        path.push(match pull {
            None => Segment::Line(small(to)),
            Some(q) => {
                let near = |p: Point| [0, 1].map(|i| p[i] + 2.0 / 3.0 * (q[i] - p[i]));
                Segment::Curve(small(near(*now)), small(near(to)), small(to))
            }
        });
        *now = to;
    };
    for i in 0..steps {
        let (p, on) = points[(from + i) % count];
        if on {
            go(&mut now, pull.take(), p);
        } else {
            if let Some(q) = pull {
                go(&mut now, pull, middle(q, p));
            }
            pull = Some(p);
        }
    }
    if pull.is_some() {
        go(&mut now, pull, start);
    }
    path.push(Segment::Close);
}
