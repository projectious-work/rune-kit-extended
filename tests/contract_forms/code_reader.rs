//! A reader of QR codes, Code 128 and Code 39, written for these tests from ISO/IEC 18004, 15417
//! and 16388. It shares nothing with the library: it takes dark and light modules only, checks all
//! that the standards demand of them and gives the text.

/// Dark is `true`; the first index is the row.
pub type Modules = Vec<Vec<bool>>;

/// The letters of the alphanumeric mode in the order of their values.
pub const ALNUM: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// Error correction codewords of a block, for each version the levels L, M, Q and H.
#[rustfmt::skip]
const EC: [[usize; 4]; 40] = [ [7, 10, 13, 17], [10, 16, 22, 28], [15, 26, 18, 22], [20, 18, 26, 16], [26, 24, 18, 22], [18, 16, 24, 28], [20, 18, 18, 26], [24, 22, 22, 26], [30, 22, 20, 24], [18, 26, 24, 28], [20, 30, 28, 24], [24, 22, 26, 28], [26, 22, 24, 22], [30, 24, 20, 24], [22, 24, 30, 24], [24, 28, 24, 30], [28, 28, 28, 28], [30, 26, 28, 28], [28, 26, 26, 26], [28, 26, 30, 28], [28, 26, 28, 30], [28, 28, 30, 24], [30, 28, 30, 30], [30, 28, 30, 30], [26, 28, 30, 30], [28, 28, 28, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30], [30, 28, 30, 30] ];

/// The number of blocks, in the same order.
#[rustfmt::skip]
const BLOCKS: [[usize; 4]; 40] = [ [1, 1, 1, 1], [1, 1, 1, 1], [1, 1, 2, 2], [1, 2, 2, 4], [1, 2, 4, 4], [2, 4, 4, 4], [2, 4, 6, 5], [2, 4, 6, 6], [2, 5, 8, 8], [4, 5, 8, 8], [4, 5, 8, 11], [4, 8, 10, 11], [4, 9, 12, 16], [4, 9, 16, 16], [6, 10, 12, 18], [6, 10, 17, 16], [6, 11, 16, 19], [6, 13, 18, 21], [7, 14, 21, 25], [8, 16, 20, 25], [8, 17, 23, 25], [9, 17, 23, 34], [9, 18, 25, 30], [10, 20, 27, 32], [12, 21, 29, 35], [12, 23, 34, 37], [12, 25, 34, 40], [13, 26, 35, 42], [14, 28, 38, 45], [15, 29, 40, 48], [16, 31, 43, 51], [17, 33, 45, 54], [18, 35, 48, 57], [19, 37, 51, 60], [19, 38, 53, 63], [20, 40, 56, 66], [21, 43, 59, 70], [22, 45, 62, 74], [24, 47, 65, 77], [25, 49, 68, 81] ];

/// The widths of bars and spaces of the values 0 to 105 of Code 128.
const CODE128: &str = "212222,222122,222221,121223,121322,131222,122213,122312,132212,221213,221312,231212,112232,122132,122231,113222,123122,123221,223211,221132,221231,213212,223112,312131,311222,321122,321221,312212,322112,322211,212123,212321,232121,111323,131123,131321,112313,132113,132311,211313,231113,231311,112133,112331,132131,113123,113321,133121,313121,211331,231131,213113,213311,213131,311123,311321,331121,312113,312311,332111,314111,221411,431111,111224,111422,121124,121421,141122,141221,112214,112412,122114,122411,142112,142211,241211,221114,413111,241112,134111,111242,121142,121241,114212,124112,124211,411212,421112,421211,212141,214121,412121,111143,111341,131141,114113,114311,411113,411311,113141,114131,311141,411131,211412,211214,211232";

/// Each sign of Code 39 with its bars and spaces, 3 for a wide one.
const CODE39: &[(char, &str)] = &[
    ('0', "111331311"),
    ('1', "311311113"),
    ('2', "113311113"),
    ('3', "313311111"),
    ('4', "111331113"),
    ('5', "311331111"),
    ('6', "113331111"),
    ('7', "111311313"),
    ('8', "311311311"),
    ('9', "113311311"),
    ('A', "311113113"),
    ('B', "113113113"),
    ('C', "313113111"),
    ('D', "111133113"),
    ('E', "311133111"),
    ('F', "113133111"),
    ('G', "111113313"),
    ('H', "311113311"),
    ('I', "113113311"),
    ('J', "111133311"),
    ('K', "311111133"),
    ('L', "113111133"),
    ('M', "313111131"),
    ('N', "111131133"),
    ('O', "311131131"),
    ('P', "113131131"),
    ('Q', "111111333"),
    ('R', "311111331"),
    ('S', "113111331"),
    ('T', "111131331"),
    ('U', "331111113"),
    ('V', "133111113"),
    ('W', "333111111"),
    ('X', "131131113"),
    ('Y', "331131111"),
    ('Z', "133131111"),
    ('-', "131111313"),
    ('.', "331111311"),
    (' ', "133111311"),
    ('$', "131313111"),
    ('/', "131311131"),
    ('+', "131113131"),
    ('%', "111313131"),
    ('*', "131131311"),
];

#[derive(Debug, PartialEq, Eq)]
pub struct Read {
    pub version: usize,
    /// 0 to 3 for L, M, Q and H.
    pub level: usize,
    pub mask: usize,
    /// 1 digits, 2 alphanumeric, 4 bytes.
    pub mode: usize,
    pub text: String,
}

fn masked(mask: usize, x: usize, y: usize) -> bool {
    0 == match mask {
        0 => (x + y) % 2,
        1 => y % 2,
        2 => x % 3,
        3 => (x + y) % 3,
        4 => (x / 3 + y / 2) % 2,
        5 => x * y % 2 + x * y % 3,
        6 => (x * y % 2 + x * y % 3) % 2,
        _ => ((x + y) % 2 + x * y % 3) % 2,
    }
}

/// The rows and columns of the middles of the alignment patterns.
fn alignment(version: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let (count, last) = (version / 7 + 2, version * 4 + 10);
    // Equal even steps from the end; the first place is always 6. Version 32 is the exception.
    let step = if version == 32 {
        26
    } else {
        (last - 6).div_ceil(2 * (count - 1)) * 2
    };
    let mut all: Vec<_> = (0..count - 1).map(|at| last - at * step).collect();
    all.push(6);
    all.reverse();
    all
}

/// Which modules are not data: patterns, timing, format and version.
fn reserved(version: usize) -> Modules {
    let size = version * 4 + 17;
    let mut out = vec![vec![false; size]; size];
    let mut fill = |x: usize, y: usize, wide: usize, high: usize| {
        for row in &mut out[y..(y + high).min(size)] {
            row[x..(x + wide).min(size)].fill(true);
        }
    };
    fill(0, 0, 9, 9);
    fill(size - 8, 0, 8, 9);
    fill(0, size - 8, 9, 8);
    fill(6, 0, 1, size);
    fill(0, 6, size, 1);
    let all = alignment(version);
    for &x in &all {
        for &y in &all {
            let corner =
                (x == 6 && y == 6) || (x == 6 && y == size - 7) || (x == size - 7 && y == 6);
            if !corner {
                fill(x - 2, y - 2, 5, 5);
            }
        }
    }
    if version >= 7 {
        fill(size - 11, 0, 3, 6);
        fill(0, size - 11, 6, 3);
    }
    out
}

/// The remainder of a division of polynomials with the coefficients 0 and 1.
fn remainder(mut value: u32, generator: u32, bits: u32) -> u32 {
    for at in (bits..32).rev() {
        if value >> at & 1 == 1 {
            value ^= generator << (at - bits);
        }
    }
    value
}

/// The 15 bits of the format for a level (0 to 3 for L, M, Q, H) and a mask.
fn format_bits(level: usize, mask: usize) -> u32 {
    let data = ([1, 0, 3, 2][level] << 3 | u32::try_from(mask).unwrap()) << 10;
    (data | remainder(data, 0b101_0011_0111, 10)) ^ 0b101_0100_0001_0010
}

/// Where the bits 14 to 0 of the format stand, in both places, as column and row.
fn format_places(size: usize) -> [Vec<(usize, usize)>; 2] {
    let line = [0, 1, 2, 3, 4, 5, 7, 8];
    let mut first: Vec<_> = line.iter().map(|&x| (x, 8)).collect();
    first.extend([7, 5, 4, 3, 2, 1, 0].map(|y| (8, y)));
    let mut second: Vec<_> = (0..7).map(|at| (8, size - 1 - at)).collect();
    second.extend((size - 8..size).map(|x| (x, 8)));
    [first, second]
}

fn finder(m: &Modules, left: usize, top: usize) -> bool {
    (0..7).all(|y| {
        (0..7).all(|x: usize| {
            let ring = x.abs_diff(3).max(usize::abs_diff(y, 3));
            m[top + y][left + x] == (ring != 2)
        })
    })
}

fn patterns(m: &Modules, version: usize) -> Result<(), String> {
    let size = m.len();
    let finders = finder(m, 0, 0) && finder(m, size - 7, 0) && finder(m, 0, size - 7);
    let light = (0..8).all(|at| {
        ![
            m[7][at],
            m[at][7],
            m[7][size - 1 - at],
            m[at][size - 8],
            m[size - 8][at],
            m[size - 1 - at][7],
        ]
        .contains(&true)
    });
    if !finders || !light {
        return Err("finder pattern".to_owned());
    }
    if !(8..size - 8).all(|at| m[6][at] == (at % 2 == 0) && m[at][6] == (at % 2 == 0)) {
        return Err("timing pattern".to_owned());
    }
    if !m[size - 8][8] {
        return Err("dark module".to_owned());
    }
    let all = alignment(version);
    for &x in &all {
        for &y in &all {
            if (x < 9 && y < 9) || (x < 9 && y > size - 9) || (x > size - 9 && y < 9) {
                continue;
            }
            let fits = (0..25).all(|at| {
                let (row, column) = (at / 5, at % 5);
                let ring = usize::abs_diff(row, 2).max(usize::abs_diff(column, 2));
                m[y + row - 2][x + column - 2] == (ring != 1)
            });
            if !fits {
                return Err(format!("alignment pattern at {x}, {y}"));
            }
        }
    }
    if version >= 7 {
        let data = u32::try_from(version).unwrap() << 12;
        let bits = data | remainder(data, 0b1_1111_0010_0101, 12);
        for at in 0..18 {
            let (long, short) = (at / 3, size - 11 + at % 3);
            let dark = bits >> at & 1 == 1;
            if m[long][short] != dark || m[short][long] != dark {
                return Err("version".to_owned());
            }
        }
    }
    Ok(())
}

/// The level and the mask that both copies of the format name.
fn format(m: &Modules) -> Result<(usize, usize), String> {
    let read = format_places(m.len()).map(|places| {
        let bits = places.iter().map(|&(x, y)| u32::from(m[y][x]));
        bits.fold(0, |sum, bit| sum << 1 | bit)
    });
    for level in 0..4 {
        for mask in 0..8 {
            if read == [format_bits(level, mask); 2] {
                return Ok((level, mask));
            }
        }
    }
    Err(format!("format {read:?}"))
}

/// All codewords in the order in which they stand in the symbol.
fn codewords(m: &Modules, version: usize, mask: usize) -> Vec<u8> {
    let (size, taken) = (m.len(), reserved(version));
    let mut bits = Vec::new();
    let mut columns: Vec<_> = (0..size).filter(|&x| x != 6).collect();
    columns.reverse();
    for (at, pair) in columns.chunks(2).enumerate() {
        for step in 0..size {
            let y = if at % 2 == 0 { size - 1 - step } else { step };
            for &x in pair {
                if !taken[y][x] {
                    bits.push(m[y][x] != masked(mask, x, y));
                }
            }
        }
    }
    let bytes = bits.as_chunks::<8>().0.iter();
    bytes
        .map(|byte| byte.iter().fold(0, |sum, &bit| sum << 1 | u8::from(bit)))
        .collect()
}

fn times(mut a: u8, mut b: u8) -> u8 {
    let mut out = 0;
    while b > 0 {
        if b & 1 == 1 {
            out ^= a;
        }
        let over = a & 0x80 != 0;
        a <<= 1;
        if over {
            a ^= 0x1d;
        }
        b >>= 1;
    }
    out
}

/// The data codewords; an error if a block is not a word of its Reed-Solomon code.
fn corrected(all: &[u8], version: usize, level: usize) -> Result<Vec<u8>, String> {
    let (check, blocks) = (EC[version - 1][level], BLOCKS[version - 1][level]);
    let data = all.len() - check * blocks;
    let (short, longer) = (data / blocks, data % blocks);
    let mut parts = vec![Vec::new(); blocks];
    let mut rest = all.iter();
    for at in 0..=short {
        let from = if at < short { 0 } else { blocks - longer };
        for part in &mut parts[from..] {
            part.push(*rest.next().unwrap());
        }
    }
    let mut out = Vec::new();
    parts.iter().for_each(|part| out.extend_from_slice(part));
    for _ in 0..check {
        for part in &mut parts {
            part.push(*rest.next().unwrap());
        }
    }
    for part in &parts {
        let mut root = 1;
        for _ in 0..check {
            if part.iter().fold(0, |sum, &word| times(sum, root) ^ word) != 0 {
                return Err("error correction".to_owned());
            }
            root = times(root, 2);
        }
    }
    Ok(out)
}

struct Bits<'a>(&'a [u8], usize);

impl Bits<'_> {
    fn take(&mut self, count: usize) -> usize {
        (0..count).fold(0, |sum, _| {
            let at = self.1;
            self.1 += 1;
            sum << 1 | usize::from(self.0[at / 8] >> (7 - at % 8) & 1)
        })
    }
}

/// The bits of the number of signs in a mode.
fn count_bits(version: usize, mode: usize) -> usize {
    let step = usize::from(version > 9) + usize::from(version > 26);
    match mode {
        1 => [10, 12, 14][step],
        2 => [9, 11, 13][step],
        _ => [8, 16, 16][step],
    }
}

fn content(data: &[u8], version: usize) -> Result<(usize, String), String> {
    let mut bits = Bits(data, 0);
    let mode = bits.take(4);
    if ![1, 2, 4].contains(&mode) {
        return Err(format!("mode {mode}"));
    }
    let count = bits.take(count_bits(version, mode));
    let mut text = Vec::new();
    let mut left = count;
    while left > 0 {
        let size = left.min([0, 3, 2, 0, 1][mode]);
        if mode == 1 {
            let value = bits.take([0, 4, 7, 10][size]);
            text.extend(format!("{value:0size$}").bytes());
        } else if mode == 2 {
            let value = bits.take([0, 6, 11][size]);
            let signs = ALNUM.as_bytes();
            if size == 2 {
                text.push(signs[value / 45]);
            }
            text.push(signs[value % 45]);
        } else {
            text.push(u8::try_from(bits.take(8)).unwrap());
        }
        left -= size;
    }
    let free = data.len() * 8 - bits.1;
    if bits.take(free.min(4)) != 0 {
        return Err("no end after the text".to_owned());
    }
    let text = String::from_utf8(text).map_err(|_| "no UTF-8".to_owned())?;
    Ok((mode, text))
}

/// Reads a QR code and checks every part of it.
pub fn read_qr(m: &Modules) -> Result<Read, String> {
    let size = m.len();
    if !(21..=177).contains(&size) || size % 4 != 1 || m.iter().any(|row| row.len() != size) {
        return Err(format!("size {size}"));
    }
    let version = (size - 17) / 4;
    patterns(m, version)?;
    let (level, mask) = format(m)?;
    let data = corrected(&codewords(m, version, mask), version, level)?;
    let (mode, text) = content(&data, version)?;
    Ok(Read {
        version,
        level,
        mask,
        mode,
        text,
    })
}

/// The data bits that a version holds at a level.
fn capacity(version: usize, level: usize) -> usize {
    let free = reserved(version).iter().flatten().filter(|t| !**t).count();
    (free / 8 - EC[version - 1][level] * BLOCKS[version - 1][level]) * 8
}

/// The smallest version that holds the text in its densest mode, or none.
pub fn smallest(text: &str, level: usize) -> Option<usize> {
    let count = text.chars().count();
    let (mode, bits) = if text.chars().all(|c| c.is_ascii_digit()) {
        (1, count / 3 * 10 + [0, 4, 7][count % 3])
    } else if text.chars().all(|c| ALNUM.contains(c)) {
        (2, count / 2 * 11 + count % 2 * 6)
    } else {
        (4, text.len() * 8)
    };
    (1..=40).find(|&v| {
        let signs = if mode == 4 { text.len() } else { count };
        signs < 1 << count_bits(v, mode) && 4 + count_bits(v, mode) + bits <= capacity(v, level)
    })
}

/// A reading of the penalty rules, where the standard leaves room: whether the light zone counts
/// for the third rule, whether a finder pattern between two light zones counts twice, and whether
/// the format is blank while the masks are compared.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    zone: bool,
    twice: bool,
    blank: bool,
}

pub fn readings() -> Vec<Reading> {
    let bit = |at: u8, place: u8| at >> place & 1 == 1;
    (0..8)
        .map(|at| Reading {
            zone: bit(at, 0),
            twice: bit(at, 1),
            blank: bit(at, 2),
        })
        .collect()
}

fn line_penalty(line: &[bool], how: Reading) -> usize {
    let mut sum = 0;
    for run in line.chunk_by(|a, b| a == b) {
        if run.len() >= 5 {
            sum += run.len() - 2;
        }
    }
    let zone = if how.zone { 4 } else { 0 };
    let mut wide = vec![false; zone];
    wide.extend_from_slice(line);
    wide.resize(wide.len() + zone, false);
    let core = [true, false, true, true, true, false, true];
    for at in 0..wide.len().saturating_sub(6) {
        if wide[at..at + 7] != core {
            continue;
        }
        let light = |from: usize| wide.get(from..from + 4) == Some(&[false; 4][..]);
        let sides = usize::from(at >= 4 && light(at - 4)) + usize::from(light(at + 7));
        sum += 40 * if how.twice { sides } else { sides.min(1) };
    }
    sum
}

fn penalty(m: &Modules, how: Reading) -> usize {
    let size = m.len();
    let mut sum = 0;
    for at in 0..size {
        let column: Vec<_> = m.iter().map(|row| row[at]).collect();
        sum += line_penalty(&m[at], how) + line_penalty(&column, how);
    }
    for y in 1..size {
        for x in 1..size {
            let all = [m[y][x], m[y - 1][x], m[y][x - 1], m[y - 1][x - 1]];
            sum += 3 * usize::from(all == [all[0]; 4]);
        }
    }
    let dark = m.iter().flatten().filter(|d| **d).count();
    // The steps of 5 % that the share of dark modules lies away from 50 %.
    sum + 10 * ((dark * 20).abs_diff(size * size * 10) / (size * size))
}

/// Whether no other mask gives a smaller penalty.
pub fn mask_is_preferred(m: &Modules, read: &Read, how: Reading) -> bool {
    let taken = reserved(read.version);
    let with = |mask: usize| {
        let mut out = m.clone();
        for (y, row) in out.iter_mut().enumerate() {
            for (x, dark) in row.iter_mut().enumerate() {
                if !taken[y][x] {
                    *dark ^= masked(read.mask, x, y) != masked(mask, x, y);
                }
            }
        }
        let bits = if how.blank {
            0
        } else {
            format_bits(read.level, mask)
        };
        for places in format_places(m.len()) {
            for (at, (x, y)) in places.into_iter().enumerate() {
                out[y][x] = bits >> (14 - at) & 1 == 1;
            }
        }
        penalty(&out, how)
    };
    let own = with(read.mask);
    (0..8).all(|mask| with(mask) >= own)
}

/// The widths of the bars and spaces of a line that begins and ends with a bar.
fn widths(line: &[bool]) -> Vec<usize> {
    line.chunk_by(|a, b| a == b).map(<[bool]>::len).collect()
}

/// Reads Code 128 with its check sign.
pub fn read_128(line: &[bool]) -> Result<String, String> {
    let all: String = widths(line).iter().map(ToString::to_string).collect();
    let Some(body) = all.strip_suffix("2331112").filter(|_| line[0]) else {
        return Err(format!("no stop in {all}"));
    };
    let table: Vec<_> = CODE128.split(',').collect();
    let mut values = Vec::new();
    for at in (0..body.len()).step_by(6) {
        let sign = body.get(at..at + 6).ok_or("a broken sign")?;
        let value = table.iter().position(|t| *t == sign);
        values.push(value.ok_or(format!("no sign {sign}"))?);
    }
    let check = values.pop().ok_or("empty")?;
    let sum = values[1..].iter().enumerate();
    let sum = sum.fold(values[0], |sum, (at, value)| sum + (at + 1) * value);
    if sum % 103 != check {
        return Err("check sign".to_owned());
    }
    let mut set = values[0];
    let (mut shifted, mut out) = (false, String::new());
    for &value in &values[1..] {
        let now = if shifted { 207 - set } else { set };
        shifted = false;
        match (now, value) {
            (105, 0..=99) => out.push_str(&format!("{value:02}")),
            (105, 100) | (103, 100) => set = 104,
            (105, 101) | (104, 101) => set = 103,
            (103 | 104, 99) => set = 105,
            (103 | 104, 98) => shifted = true,
            (103, 64..=95) => out.push(char::from(u8::try_from(value - 64).unwrap())),
            (103 | 104, 0..=95) => out.push(char::from(u8::try_from(value + 32).unwrap())),
            _ => return Err(format!("sign {value} in the set {now}")),
        }
    }
    Ok(out)
}

/// Reads Code 39 without the two stars.
pub fn read_39(line: &[bool]) -> Result<String, String> {
    let all = widths(line);
    let wide = *all.iter().max().ok_or("empty")?;
    if !(2..=3).contains(&wide) || all.iter().any(|w| *w != 1 && *w != wide) {
        return Err(format!("widths {all:?}"));
    }
    let mut out = String::new();
    for sign in all.chunks(10) {
        let shape: String = sign[..sign.len().min(9)]
            .iter()
            .map(|w| if *w == 1 { '1' } else { '3' })
            .collect();
        let found = CODE39.iter().find(|(_, s)| *s == shape);
        out.push(found.ok_or(format!("no sign {shape}"))?.0);
        if sign.get(9).is_some_and(|gap| *gap != 1) {
            return Err("a wide gap".to_owned());
        }
    }
    let text = out.strip_prefix('*').and_then(|t| t.strip_suffix('*'));
    text.map(str::to_owned).ok_or(format!("no stars in {out}"))
}
