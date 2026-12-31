//! QR codes, model 2, versions 1 to 40 (ISO/IEC 18004).
//!
//! The text goes into one segment: digits, the capital letters of the standard, or bytes of
//! UTF-8. The smallest version that holds it is taken, and the mask that disturbs a reader least.

use super::{BarcodeModules, CodeError};

/// How much of a QR code may be dirty or covered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QrLevel {
    /// About 7 percent.
    Low,
    /// About 15 percent, the usual one.
    #[default]
    Medium,
    /// About 25 percent.
    Quartile,
    /// About 30 percent.
    High,
}

/// The correction bytes of each block, by level and version.
const CORRECTION: [[u8; 40]; 4] = [
    [
        7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30,
        30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28,
        28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    ],
    [
        13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30,
        30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30,
        30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
];
/// The blocks, by level and version.
const BLOCKS: [[u8; 40]; 4] = [
    [
        1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13,
        14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25,
    ],
    [
        1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23,
        25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
    ],
    [
        1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29,
        34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68,
    ],
    [
        1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35,
        37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81,
    ],
];
const LETTERS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// Makes the QR code of a text.
///
/// ```
/// # use rune_kit_extended::model::form::{QrLevel, qr_code};
/// let code = qr_code("https://example.com", QrLevel::Medium)?;
/// assert_eq!((code.width(), code.height()), (25, 25));
/// # Ok::<(), rune_kit_extended::model::form::CodeError>(())
/// ```
///
/// # Errors
///
/// `Empty` without a text, `TooLong` if it does not fit into version 40 at this level.
pub fn qr_code(text: &str, level: QrLevel) -> Result<BarcodeModules, CodeError> {
    if text.is_empty() {
        return Err(CodeError::Empty);
    }
    let mode = Mode::of(text);
    let count = text.len();
    let fits = |version: &usize| {
        let bits = 4 + mode.count_bits(*version) + mode.data_bits(count);
        bits <= data_bytes(*version, level) * 8
    };
    // No version holds more, so a huge text costs nothing.
    let version = (1..=40).find(fits).ok_or(CodeError::TooLong)?;
    let data = segment(text, mode, version, data_bytes(version, level));
    let mut grid = Grid::new(version);
    grid.functions();
    grid.place(&with_correction(&data, version, level));
    let mask = (0..8).min_by_key(|mask| {
        let mut masked = grid.clone();
        masked.finish(*mask, level);
        masked.penalty()
    });
    grid.finish(mask.unwrap_or(0), level);
    Ok(BarcodeModules {
        width: grid.size,
        height: grid.size,
        quiet: 4,
        dark: grid.dark,
        text: text.to_owned(),
    })
}

#[derive(Clone, Copy)]
enum Mode {
    Digits,
    Letters,
    Bytes,
}

impl Mode {
    fn of(text: &str) -> Mode {
        if text.bytes().all(|b| b.is_ascii_digit()) {
            Mode::Digits
        } else if text.chars().all(|c| LETTERS.contains(c)) {
            Mode::Letters
        } else {
            Mode::Bytes
        }
    }

    fn sign(self) -> u32 {
        match self {
            Mode::Digits => 1,
            Mode::Letters => 2,
            Mode::Bytes => 4,
        }
    }

    /// The bits that say how long the text is.
    fn count_bits(self, version: usize) -> usize {
        let step = usize::from(version > 9) + usize::from(version > 26);
        match self {
            Mode::Digits => 10 + 2 * step,
            Mode::Letters => 9 + 2 * step,
            Mode::Bytes => 8 + 8 * step.min(1),
        }
    }

    fn data_bits(self, count: usize) -> usize {
        match self {
            Mode::Digits => count / 3 * 10 + [0, 4, 7][count % 3],
            Mode::Letters => count / 2 * 11 + count % 2 * 6,
            Mode::Bytes => count.saturating_mul(8),
        }
    }
}

/// The modules of a version for data and correction, in bits.
fn raw_bits(version: usize) -> usize {
    let mut bits = (16 * version + 128) * version + 64;
    if version >= 2 {
        let marks = version / 7 + 2;
        bits -= (25 * marks - 10) * marks - 55;
        if version >= 7 {
            bits -= 36;
        }
    }
    bits
}

fn blocks(version: usize, level: QrLevel) -> usize {
    usize::from(BLOCKS[level as usize][version - 1])
}

fn correction(version: usize, level: QrLevel) -> usize {
    usize::from(CORRECTION[level as usize][version - 1])
}

fn data_bytes(version: usize, level: QrLevel) -> usize {
    raw_bits(version) / 8 - blocks(version, level) * correction(version, level)
}

struct Bits(Vec<bool>);

impl Bits {
    fn push(&mut self, value: u32, count: usize) {
        self.0
            .extend((0..count).rev().map(|at| value >> at & 1 == 1));
    }
}

/// The text as data bytes, filled up to `capacity`.
fn segment(text: &str, mode: Mode, version: usize, capacity: usize) -> Vec<u8> {
    let mut bits = Bits(Vec::with_capacity(capacity * 8));
    bits.push(mode.sign(), 4);
    bits.push(text.len() as u32, mode.count_bits(version));
    match mode {
        Mode::Digits => {
            for part in text.as_bytes().chunks(3) {
                let number = part.iter().fold(0, |n, b| n * 10 + u32::from(b - b'0'));
                bits.push(number, part.len() * 3 + 1);
            }
        }
        Mode::Letters => {
            let place = |b: &u8| LETTERS.find(char::from(*b)).unwrap_or(0) as u32;
            for part in text.as_bytes().chunks(2) {
                let number = part.iter().fold(0, |n, b| n * 45 + place(b));
                bits.push(number, part.len() * 5 + 1);
            }
        }
        Mode::Bytes => text.bytes().for_each(|b| bits.push(u32::from(b), 8)),
    }
    let end = (capacity * 8 - bits.0.len()).min(4);
    bits.push(0, end);
    while !bits.0.len().is_multiple_of(8) {
        bits.0.push(false);
    }
    let byte = |bits: &[bool]| bits.iter().fold(0, |n, bit| n << 1 | u8::from(*bit));
    let mut bytes: Vec<u8> = bits.0.chunks(8).map(byte).collect();
    let missing = capacity - bytes.len();
    bytes.extend([0xEC, 0x11].into_iter().cycle().take(missing));
    bytes
}

/// Multiplies in the field of 256 elements that the correction calculates in.
fn times(a: u8, b: u8) -> u8 {
    (0..8).rev().fold(0, |out: u8, at| {
        let carry = u8::from(out >> 7 == 1) * 0x1D;
        (out << 1) ^ carry ^ ((b >> at & 1) * a)
    })
}

/// The divisor for `degree` correction bytes, without its leading 1.
fn divisor(degree: usize) -> Vec<u8> {
    let mut out = vec![0; degree];
    out[degree - 1] = 1;
    let mut root = 1;
    for _ in 0..degree {
        for at in 0..degree {
            out[at] = times(out[at], root) ^ out.get(at + 1).copied().unwrap_or(0);
        }
        root = times(root, 2);
    }
    out
}

fn remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut out = vec![0; divisor.len()];
    for byte in data {
        let factor = byte ^ out[0];
        out.rotate_left(1);
        out[divisor.len() - 1] = 0;
        for (value, by) in out.iter_mut().zip(divisor) {
            *value ^= times(*by, factor);
        }
    }
    out
}

/// The data in blocks with their correction, woven together.
fn with_correction(data: &[u8], version: usize, level: QrLevel) -> Vec<u8> {
    let (count, extra) = (blocks(version, level), correction(version, level));
    let whole = raw_bits(version) / 8;
    // The last blocks are one byte longer if the bytes do not share out evenly.
    let short = data.len() / count;
    let long_from = count - data.len() % count;
    let divisor = divisor(extra);
    let mut from = 0;
    let parts = (0..count).map(|block| {
        let len = short + usize::from(block >= long_from);
        let part = &data[from..from + len];
        from += len;
        (part, remainder(part, &divisor))
    });
    let parts: Vec<(&[u8], Vec<u8>)> = parts.collect();
    let mut out = Vec::with_capacity(whole);
    for at in 0..=short {
        out.extend(parts.iter().filter_map(|(data, _)| data.get(at)));
    }
    for at in 0..extra {
        out.extend(parts.iter().filter_map(|(_, more)| more.get(at)));
    }
    out
}

#[derive(Clone)]
struct Grid {
    version: usize,
    size: usize,
    dark: Vec<bool>,
    /// Whether the module belongs to the pattern and not to the data.
    fixed: Vec<bool>,
}

impl Grid {
    fn new(version: usize) -> Grid {
        let size = version * 4 + 17;
        Grid {
            version,
            size,
            dark: vec![false; size * size],
            fixed: vec![false; size * size],
        }
    }

    fn at(&self, x: usize, y: usize) -> bool {
        self.dark[y * self.size + x]
    }

    fn fix(&mut self, x: usize, y: usize, dark: bool) {
        self.dark[y * self.size + x] = dark;
        self.fixed[y * self.size + x] = true;
    }

    /// The square rings around a point: a corner mark (`reach` 4) or a small mark (2).
    fn mark(&mut self, x: usize, y: usize, reach: usize) {
        for row in y.saturating_sub(reach)..=(y + reach).min(self.size - 1) {
            for column in x.saturating_sub(reach)..=(x + reach).min(self.size - 1) {
                let ring = x.abs_diff(column).max(y.abs_diff(row));
                let light = if reach == 4 {
                    ring == 2 || ring == 4
                } else {
                    ring == 1
                };
                self.fix(column, row, !light);
            }
        }
    }

    fn mark_places(&self) -> Vec<usize> {
        if self.version == 1 {
            return Vec::new();
        }
        let count = self.version / 7 + 2;
        let step = (self.version * 8 + count * 3 + 5) / (count * 4 - 4) * 2;
        let from_end = (0..count - 1).map(|at| self.size - 7 - at * step);
        let mut places: Vec<usize> = from_end.collect();
        places.push(6);
        places.reverse();
        places
    }

    fn functions(&mut self) {
        let last = self.size - 1;
        for at in 0..self.size {
            self.fix(6, at, at % 2 == 0);
            self.fix(at, 6, at % 2 == 0);
        }
        self.mark(3, 3, 4);
        self.mark(last - 3, 3, 4);
        self.mark(3, last - 3, 4);
        let places = self.mark_places();
        for &x in &places {
            for &y in &places {
                let corner =
                    (x == 6 && y == 6) || (x == 6 && y == last - 6) || (x == last - 6 && y == 6);
                if !corner {
                    self.mark(x, y, 2);
                }
            }
        }
        // Holds the place of the format until the mask is known.
        self.format(0, QrLevel::Low);
        if self.version >= 7 {
            let version = self.version as u32;
            let rest = (0..12).fold(version, |rest, _| (rest << 1) ^ ((rest >> 11) * 0x1F25));
            let bits = version << 12 | rest;
            for at in 0..18 {
                let dark = bits >> at & 1 == 1;
                let (far, near) = (self.size - 11 + at % 3, at / 3);
                self.fix(far, near, dark);
                self.fix(near, far, dark);
            }
        }
    }

    fn format(&mut self, mask: u32, level: QrLevel) {
        let level = match level {
            QrLevel::Low => 1,
            QrLevel::Medium => 0,
            QrLevel::Quartile => 3,
            QrLevel::High => 2,
        };
        let data = level << 3 | mask;
        let rest = (0..10).fold(data, |rest, _| (rest << 1) ^ ((rest >> 9) * 0x537));
        let bits = (data << 10 | rest) ^ 0x5412;
        let last = self.size - 1;
        for at in 0..15 {
            let dark = bits >> at & 1 == 1;
            // Around the first corner, past the lines of the pattern.
            let (x, y) = match at {
                0..=5 => (8, at),
                6 => (8, 7),
                7 => (8, 8),
                8 => (7, 8),
                _ => (14 - at, 8),
            };
            self.fix(x, y, dark);
            // Shared between the other two.
            if at < 8 {
                self.fix(last - at, 8, dark);
            } else {
                self.fix(8, last - 14 + at, dark);
            }
        }
        self.fix(8, last - 7, true);
    }

    /// Puts the bytes into the free modules, in pairs of columns from the right, up and down.
    fn place(&mut self, bytes: &[u8]) {
        let mut at = 0;
        let mut right = self.size - 1;
        let mut up = true;
        loop {
            for step in 0..self.size {
                let y = if up { self.size - 1 - step } else { step };
                for x in [right, right - 1] {
                    let place = y * self.size + x;
                    if !self.fixed[place] && at < bytes.len() * 8 {
                        self.dark[place] = bytes[at / 8] >> (7 - at % 8) & 1 == 1;
                        at += 1;
                    }
                }
            }
            up = !up;
            // The upright line of the pattern belongs to no pair.
            right = match right {
                1 => return,
                8 => 5,
                _ => right - 2,
            };
        }
    }

    /// Turns the data modules of the mask and writes the format.
    fn finish(&mut self, mask: u32, level: QrLevel) {
        for y in 0..self.size {
            for x in 0..self.size {
                let turn = match mask {
                    0 => (x + y) % 2,
                    1 => y % 2,
                    2 => x % 3,
                    3 => (x + y) % 3,
                    4 => (x / 3 + y / 2) % 2,
                    5 => x * y % 2 + x * y % 3,
                    6 => (x * y % 2 + x * y % 3) % 2,
                    _ => ((x + y) % 2 + x * y % 3) % 2,
                };
                let place = y * self.size + x;
                self.dark[place] ^= turn == 0 && !self.fixed[place];
            }
        }
        self.format(mask, level);
    }

    /// How much the pattern disturbs a reader, by the four rules of the standard.
    fn penalty(&self) -> usize {
        let line = |line: usize, upright: bool| {
            let module = move |at: usize| {
                if upright {
                    self.at(line, at)
                } else {
                    self.at(at, line)
                }
            };
            line_penalty(&(0..self.size).map(module).collect::<Vec<_>>())
        };
        let lines = (0..self.size).map(|at| line(at, false) + line(at, true));
        let mut out: usize = lines.sum();
        for y in 1..self.size {
            for x in 1..self.size {
                let one = self.at(x, y);
                let same = one == self.at(x - 1, y)
                    && one == self.at(x, y - 1)
                    && one == self.at(x - 1, y - 1);
                out += usize::from(same) * 3;
            }
        }
        let dark = self.dark.iter().filter(|dark| **dark).count();
        let all = self.dark.len();
        // Ten for each full five percent away from the half.
        out + (dark * 20).abs_diff(all * 10) / all * 10
    }
}

/// The rules for one row or column: long runs, and what looks like a corner mark.
fn line_penalty(line: &[bool]) -> usize {
    let mut out = 0;
    let mut run = 0;
    for (at, module) in line.iter().enumerate() {
        run = if at > 0 && line[at - 1] == *module {
            run + 1
        } else {
            1
        };
        out += match run {
            5 => 3,
            6.. => 1,
            _ => 0,
        };
    }
    // Outside the code all is light.
    let dark = |at: isize| usize::try_from(at).is_ok_and(|at| line.get(at) == Some(&true));
    const MARK: [bool; 7] = [true, false, true, true, true, false, true];
    for from in 0..line.len().saturating_sub(MARK.len() - 1) as isize {
        if (0..7).all(|at| dark(from + at) == MARK[at as usize]) {
            let light = |range: std::ops::Range<isize>| range.clone().all(|at| !dark(at));
            out += 40 * usize::from(light(from - 4..from));
            out += 40 * usize::from(light(from + 7..from + 11));
        }
    }
    out
}
