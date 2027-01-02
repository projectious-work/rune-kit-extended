//! Unpacks data packed with Deflate (RFC 1950 and 1951), as PDF files hold it.

/// Reads bits, the lowest of each byte first.
struct Bits<'a> {
    content: &'a [u8],
    at: usize,
    hold: u32,
    count: u32,
}

impl Bits<'_> {
    fn take(&mut self, n: u32) -> Option<u32> {
        while self.count < n {
            self.hold |= u32::from(*self.content.get(self.at)?) << self.count;
            self.at += 1;
            self.count += 8;
        }
        let out = self.hold & ((1 << n) - 1);
        self.hold >>= n;
        self.count -= n;
        Some(out)
    }
}

/// How many codes of each length there are, and their signs in order.
struct Codes {
    counts: [u16; 16],
    signs: Vec<u16>,
}

impl Codes {
    fn new(lengths: &[u8]) -> Codes {
        let mut counts = [0_u16; 16];
        for l in lengths {
            counts[usize::from(*l & 15)] += 1;
        }
        counts[0] = 0;
        let mut signs = Vec::new();
        for length in 1..16_u8 {
            let of_length = (0_u16..).zip(lengths).filter(|(_, l)| **l == length);
            signs.extend(of_length.map(|(s, _)| s));
        }
        Codes { counts, signs }
    }

    fn read(&self, bits: &mut Bits) -> Option<u16> {
        let (mut code, mut first, mut index) = (0_u32, 0_u32, 0_u32);
        for count in &self.counts[1..] {
            code |= bits.take(1)?;
            let count = u32::from(*count);
            if code < first + count {
                return self.signs.get((index + code - first) as usize).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

const LENGTHS: [(u16, u8); 29] = [
    (3, 0),
    (4, 0),
    (5, 0),
    (6, 0),
    (7, 0),
    (8, 0),
    (9, 0),
    (10, 0),
    (11, 1),
    (13, 1),
    (15, 1),
    (17, 1),
    (19, 2),
    (23, 2),
    (27, 2),
    (31, 2),
    (35, 3),
    (43, 3),
    (51, 3),
    (59, 3),
    (67, 4),
    (83, 4),
    (99, 4),
    (115, 4),
    (131, 5),
    (163, 5),
    (195, 5),
    (227, 5),
    (258, 0),
];

/// The codes for the lengths of a block that brings its own.
fn own_codes(bits: &mut Bits) -> Option<(Codes, Codes)> {
    const ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let signs = bits.take(5)? as usize + 257;
    let distances = bits.take(5)? as usize + 1;
    let given = bits.take(4)? as usize + 4;
    let mut lengths = [0_u8; 19];
    for place in &ORDER[..given] {
        lengths[*place] = u8::try_from(bits.take(3)?).ok()?;
    }
    let codes = Codes::new(&lengths);
    let mut lengths = Vec::with_capacity(signs + distances);
    while lengths.len() < signs + distances {
        let (value, times) = match codes.read(bits)? {
            16 => (*lengths.last()?, bits.take(2)? + 3),
            17 => (0, bits.take(3)? + 3),
            18 => (0, bits.take(7)? + 11),
            n => (u8::try_from(n).ok()?, 1),
        };
        lengths.extend(std::iter::repeat_n(value, times as usize));
    }
    let (signs, rest) = lengths.split_at(signs);
    Some((Codes::new(signs), Codes::new(rest.get(..distances)?)))
}

fn fixed_codes() -> (Codes, Codes) {
    let mut lengths = [8_u8; 288];
    lengths[144..256].fill(9);
    lengths[256..280].fill(7);
    (Codes::new(&lengths), Codes::new(&[5; 30]))
}

/// The unpacked data, at most `most` bytes. Of damaged data, what could be read.
pub(crate) fn inflate(content: &[u8], most: usize) -> Vec<u8> {
    let mut out = Vec::new();
    // The two bytes in front name the method and hold a sum.
    let mut bits = Bits {
        content: content.get(2..).unwrap_or(&[]),
        at: 0,
        hold: 0,
        count: 0,
    };
    while let Some(last) = block(&mut bits, &mut out, most) {
        if last {
            break;
        }
    }
    out
}

/// Unpacks a block; tells whether it was the last.
fn block(bits: &mut Bits, out: &mut Vec<u8>, most: usize) -> Option<bool> {
    let last = bits.take(1)? == 1;
    let (signs, distances) = match bits.take(2)? {
        0 => {
            (bits.hold, bits.count) = (0, 0);
            let length = bits.take(16)? as usize;
            bits.take(16)?;
            let data = bits.content.get(bits.at..bits.at + length)?;
            bits.at += length;
            if out.len() + length > most {
                return None;
            }
            out.extend_from_slice(data);
            return Some(last);
        }
        1 => fixed_codes(),
        2 => own_codes(bits)?,
        _ => return None,
    };
    loop {
        let sign = signs.read(bits)?;
        if out.len() >= most {
            return None;
        }
        match sign {
            0..=255 => out.push(u8::try_from(sign).ok()?),
            256 => return Some(last),
            _ => {
                let (base, more) = *LENGTHS.get(usize::from(sign) - 257)?;
                let length = usize::from(base) + bits.take(more.into())? as usize;
                let code = u32::from(distances.read(bits)?);
                let distance = if code < 4 {
                    code + 1
                } else if code < 30 {
                    let more = code / 2 - 1;
                    ((2 + code % 2) << more) + 1 + bits.take(more)?
                } else {
                    return None;
                };
                let from = out.len().checked_sub(distance as usize)?;
                for i in from..from + length {
                    out.push(out[i]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_what_zlib_packed() {
        // zlib.compress(b"hello hello hello hello") with fixed codes
        let packed = [
            0x78, 0x9C, 0xCB, 0x48, 0xCD, 0xC9, 0xC9, 0x57, 0xC8, 0x40, 0x27, 0x01, 0x68, 0x03,
            0x08, 0xB1,
        ];
        assert_eq!(inflate(&packed, 100), b"hello hello hello hello");
        assert!(inflate(&packed, 10).len() <= 10 + 258);
        for end in 0..packed.len() {
            inflate(&packed[..end], 100);
        }
    }
}
