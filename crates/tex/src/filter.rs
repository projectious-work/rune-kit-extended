//! Unpacks the data of streams in PDF files.

use crate::inflate::inflate;
use crate::pdf_file::{Dict, Value};
use crate::work;

/// The most bytes that a stream may have when it is unpacked.
pub(crate) const MOST_UNPACKED: usize = 64 * 1024 * 1024;
/// The most ways of packing on top of each other.
const MOST_FILTERS: usize = 8;

/// The data as far as it can be unpacked, and the name of the way that is left: pictures have ways
/// of their own. `find` gives an entry, whatever it refers to.
pub(crate) fn unpack(
    data: &[u8],
    dict: &Dict,
    find: &dyn Fn(&Value) -> Option<Value>,
) -> Option<(Vec<u8>, Option<String>)> {
    let entry = |long: &str, short: &str| dict.get(long).or(dict.get(short)).and_then(find);
    let list = |value: Option<Value>| match value {
        Some(Value::Array(list)) => list.iter().map(find).collect(),
        value => vec![value],
    };
    let filters: Vec<Option<Value>> = list(entry("Filter", "F"));
    let parms: Vec<Option<Value>> = list(entry("DecodeParms", "DP"));
    if filters.len() > MOST_FILTERS {
        return None;
    }
    let mut data = data.to_vec();
    for (i, filter) in filters.iter().enumerate() {
        // Small data can become very large.
        work::spend(data.len() / 50);
        if work::is_spent() {
            return None;
        }
        let Some(name) = filter.as_ref().and_then(Value::name) else {
            continue;
        };
        let parms = parms.get(i).cloned().flatten();
        let parms = parms.as_ref().and_then(Value::dict);
        data = match name {
            "FlateDecode" | "Fl" => with_lines(inflate(&data, MOST_UNPACKED), parms)?,
            "LZWDecode" | "LZW" => {
                let early = parms.and_then(|p| p.get("EarlyChange")?.number()) != Some(0.0);
                with_lines(lzw(&data, early), parms)?
            }
            "ASCIIHexDecode" | "AHx" => hex(&data),
            "ASCII85Decode" | "A85" => base85(&data),
            "RunLengthDecode" | "RL" => runs(&data),
            _ => return Some((data, Some(name.to_string()))),
        };
        work::spend(data.len() / 50);
    }
    Some((data, None))
}

/// A whole number of an entry, if it is a sensible size.
pub(crate) fn whole(dict: &Dict, name: &str) -> Option<usize> {
    whole_of(dict.get(name)?)
}

pub(crate) fn whole_of(value: &Value) -> Option<usize> {
    let n = value.number()?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is compared first"
    )]
    (0.0..=1e9).contains(&n).then_some(n as usize)
}

/// Takes back that each line holds only how it differs from the one before.
fn with_lines(data: Vec<u8>, parms: Option<&Dict>) -> Option<Vec<u8>> {
    let Some(parms) = parms else {
        return Some(data);
    };
    let of = |name: &str, other: usize| whole(parms, name).unwrap_or(other);
    let kind = of("Predictor", 1);
    if kind < 2 {
        return Some(data);
    }
    let (colors, bits) = (of("Colors", 1).clamp(1, 64), of("BitsPerComponent", 8));
    let line = (of("Columns", 1).checked_mul(colors * bits.min(16))?).div_ceil(8);
    let step = (colors * bits).div_ceil(8).max(1);
    if line == 0 {
        return None;
    }
    if kind == 2 {
        let mut data = data;
        if bits == 8 {
            for line in data.chunks_mut(line) {
                for i in step..line.len() {
                    line[i] = line[i].wrapping_add(line[i - step]);
                }
            }
        }
        return Some(data);
    }
    let mut out: Vec<u8> = Vec::with_capacity(data.len());
    let mut above = vec![0_u8; line];
    for packed in data.chunks(line + 1) {
        let mut now = packed[1..].to_vec();
        now.resize(line, 0);
        for i in 0..line {
            let left = if i >= step { now[i - step] } else { 0 };
            let corner = if i >= step { above[i - step] } else { 0 };
            let up = above[i];
            let guess = match packed[0] {
                1 => left,
                2 => up,
                3 => u8::midpoint(left, up),
                4 => nearest(left, up, corner),
                _ => 0,
            };
            now[i] = now[i].wrapping_add(guess);
        }
        out.extend_from_slice(&now);
        above = now;
    }
    Some(out)
}

/// The neighbour that lies nearest to `left + up - corner`.
fn nearest(left: u8, up: u8, corner: u8) -> u8 {
    let (a, b, c) = (i32::from(left), i32::from(up), i32::from(corner));
    let whole = a + b - c;
    let (a, b, c) = ((whole - a).abs(), (whole - b).abs(), (whole - c).abs());
    if a <= b && a <= c {
        left
    } else if b <= c {
        up
    } else {
        corner
    }
}

fn hex(data: &[u8]) -> Vec<u8> {
    let digits = data.iter().take_while(|b| **b != b'>');
    let digits: Vec<u32> = digits.filter_map(|b| char::from(*b).to_digit(16)).collect();
    let pair = |d: &[u32]| u8::try_from(d[0] * 16 + d.get(1).copied().unwrap_or(0)).unwrap_or(0);
    digits.chunks(2).map(pair).collect()
}

fn base85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut group: Vec<u32> = Vec::new();
    let mut put = |group: &mut Vec<u32>| {
        let count = group.len();
        if count > 1 {
            group.resize(5, 84);
            let add = |n: u32, d: &u32| n.wrapping_mul(85).wrapping_add(*d);
            let n = group.iter().fold(0, add);
            out.extend_from_slice(&n.to_be_bytes()[..count - 1]);
        }
        group.clear();
    };
    for b in data {
        match b {
            b'z' if group.is_empty() => {
                group.resize(5, 0);
                put(&mut group);
            }
            b'!'..=b'u' => {
                group.push(u32::from(b - b'!'));
                if group.len() == 5 {
                    put(&mut group);
                }
            }
            b'~' => break,
            _ => {}
        }
    }
    put(&mut group);
    out
}

fn runs(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(b) = data.get(at).copied() {
        at += 1;
        if b == 128 || out.len() > MOST_UNPACKED {
            break;
        }
        if b < 128 {
            let end = (at + usize::from(b) + 1).min(data.len());
            out.extend_from_slice(&data[at..end]);
            at = end;
        } else if let Some(again) = data.get(at) {
            out.extend(std::iter::repeat_n(*again, 257 - usize::from(b)));
            at += 1;
        }
    }
    out
}

fn lzw(data: &[u8], early: bool) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    // Where each word stands in what was unpacked.
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut before: Option<(usize, usize)> = None;
    let (mut hold, mut count, mut size) = (0_u32, 0, 9);
    for b in data {
        hold = hold << 8 | u32::from(*b);
        count += 8;
        if count < size {
            continue;
        }
        count -= size;
        let code = (hold >> count & ((1 << size) - 1)) as usize;
        hold &= (1 << count) - 1;
        if code == 256 {
            words.clear();
            before = None;
            size = 9;
            continue;
        }
        if code == 257 || out.len() > MOST_UNPACKED {
            break;
        }
        let from = out.len();
        match (u8::try_from(code), before) {
            (Ok(b), _) => out.push(b),
            (_, Some((a, b))) if code == 258 + words.len() => {
                out.extend_from_within(a..b);
                out.push(out[from]);
            }
            _ => match words.get(code.wrapping_sub(258)) {
                Some((a, b)) => out.extend_from_within(*a..*b),
                None => break,
            },
        }
        if let Some((a, b)) = before
            && words.len() < 4096
        {
            // The word before with the first sign of this one, which stands right behind it.
            words.push((a, b + 1));
        }
        before = Some((from, out.len()));
        let known = 258 + words.len() + usize::from(early);
        size = match known {
            0..=511 => 9,
            512..=1023 => 10,
            1024..=2047 => 11,
            _ => 12,
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_file::read_dict;

    fn plain(data: &[u8], dict: &str) -> Vec<u8> {
        unpack(data, &read_dict(dict), &|v| Some(v.clone()))
            .unwrap()
            .0
    }

    #[test]
    fn each_way_of_packing_is_undone() {
        assert_eq!(plain(b"48 65 6C6c 6F>", "/Filter/ASCIIHexDecode"), b"Hello");
        assert_eq!(plain(b"87cURDZ~>", "/Filter[/ASCII85Decode]"), b"Hello");
        assert_eq!(plain(&[1, 7, 8, 254, 9, 128], "/F/RL"), [7, 8, 9, 9, 9]);
        let packed = [0x80, 0x0B, 0x60, 0x50, 0x22, 0x0C, 0x0C, 0x85, 0x01];
        assert_eq!(
            plain(&packed, "/Filter/LZWDecode"),
            [45, 45, 45, 45, 45, 65, 45, 45, 45, 66]
        );
    }

    #[test]
    fn lines_are_put_together() {
        let parms = read_dict("/Predictor 12/Columns 2");
        let data = vec![2, 1, 2, 2, 1, 1, 1, 5, 1];
        assert_eq!(with_lines(data, Some(&parms)).unwrap(), [1, 2, 2, 3, 5, 6]);
    }

    #[test]
    fn nonsense_does_no_harm() {
        let junk: Vec<u8> = (0..2000_u32).map(|n| (n * n % 251) as u8).collect();
        for name in [
            "LZWDecode",
            "RunLengthDecode",
            "ASCII85Decode",
            "FlateDecode",
        ] {
            for cut in 0..50 {
                let text = format!("/Filter/{name}/DecodeParms<</Predictor 15/Columns 7>>");
                plain(&junk[cut..], &text);
            }
        }
    }
}
