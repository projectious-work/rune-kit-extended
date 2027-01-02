//! Readers of their own for the files that the library writes: ZIP, PNG and PDF.

/// The files of a ZIP archive with their names, and the date of each.
pub struct Entry {
    pub name: String,
    pub year: u32,
    pub bytes: Vec<u8>,
}

fn number(bytes: &[u8], at: usize, count: usize) -> usize {
    bytes[at..at + count]
        .iter()
        .rev()
        .fold(0, |all, byte| all * 256 + usize::from(*byte))
}

pub fn unzip(bytes: &[u8]) -> Vec<Entry> {
    let end = (0..=bytes.len() - 22)
        .rev()
        .find(|at| bytes[*at..].starts_with(b"PK\x05\x06"));
    let end = end.expect("the end of the directory");
    let (count, mut at) = (number(bytes, end + 10, 2), number(bytes, end + 16, 4));
    let mut all = Vec::new();
    for _ in 0..count {
        assert!(
            bytes[at..].starts_with(b"PK\x01\x02"),
            "an entry of the directory"
        );
        let (method, packed, size) = (
            number(bytes, at + 10, 2),
            number(bytes, at + 20, 4),
            number(bytes, at + 24, 4),
        );
        let [name, extra, note] = [28, 30, 32].map(|part| number(bytes, at + part, 2));
        let local = number(bytes, at + 42, 4);
        assert!(
            bytes[local..].starts_with(b"PK\x03\x04"),
            "the entry itself"
        );
        let start = local + 30 + number(bytes, local + 26, 2) + number(bytes, local + 28, 2);
        let data = &bytes[start..start + packed];
        let plain = match method {
            0 => data.to_vec(),
            8 => miniz_oxide::inflate::decompress_to_vec(data).unwrap(),
            _ => panic!("method {method}"),
        };
        assert_eq!(plain.len(), size);
        all.push(Entry {
            name: String::from_utf8(bytes[at + 46..at + 46 + name].to_vec()).unwrap(),
            year: 1980 + (number(bytes, at + 14, 2) >> 9) as u32,
            bytes: plain,
        });
        at += 46 + name + extra + note;
    }
    all
}

/// The chunks of a PNG file: name and content.
pub fn png_chunks(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    let long = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let (mut at, mut all) = (8, Vec::new());
    while at < bytes.len() {
        let size = long(at);
        let name = String::from_utf8(bytes[at + 4..at + 8].to_vec()).unwrap();
        all.push((name, bytes[at + 8..at + 8 + size].to_vec()));
        at += 12 + size;
    }
    all
}

/// Width, height and RGBA pixels of a PNG file with 8 bits and 3 or 4 parts for each pixel.
pub fn png(bytes: &[u8]) -> (usize, usize, Vec<u8>) {
    let chunks = png_chunks(bytes);
    let head = &chunks[0].1;
    let side = |at: usize| u32::from_be_bytes(head[at..at + 4].try_into().unwrap()) as usize;
    let (width, height) = (side(0), side(4));
    assert_eq!((head[8], head[12]), (8, 0), "8 bits, not interlaced");
    let parts = match head[9] {
        2 => 3,
        6 => 4,
        kind => panic!("color type {kind}"),
    };
    let packed: Vec<u8> = chunks
        .iter()
        .filter(|c| c.0 == "IDAT")
        .flat_map(|c| c.1.clone())
        .collect();
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&packed).unwrap();
    let row = width * parts;
    let mut all: Vec<u8> = Vec::with_capacity(row * height);
    for y in 0..height {
        let line = &raw[y * (row + 1)..(y + 1) * (row + 1)];
        for x in 0..row {
            let left = if x >= parts {
                all[y * row + x - parts]
            } else {
                0
            };
            let up = if y > 0 { all[(y - 1) * row + x] } else { 0 };
            let corner = if x >= parts && y > 0 {
                all[(y - 1) * row + x - parts]
            } else {
                0
            };
            let guess = match line[0] {
                0 => 0,
                1 => left,
                2 => up,
                3 => u8::midpoint(left, up),
                4 => {
                    let [a, b, c] = [left, up, corner].map(i32::from);
                    let near = |part: i32| (a + b - c - part).abs();
                    if near(a) <= near(b) && near(a) <= near(c) {
                        left
                    } else if near(b) <= near(c) {
                        up
                    } else {
                        corner
                    }
                }
                kind => panic!("filter {kind}"),
            };
            all.push(line[x + 1].wrapping_add(guess));
        }
    }
    if parts == 3 {
        all = all
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|[r, g, b]| [*r, *g, *b, 255])
            .collect();
    }
    (width, height, all)
}

/// A PDF file as text: what stands between its streams, and its streams unpacked.
pub struct Pdf {
    pub outside: String,
    pub streams: Vec<Vec<u8>>,
}

pub fn pdf(bytes: &[u8]) -> Pdf {
    assert!(bytes.starts_with(b"%PDF-"));
    let find = |from: usize, words: &[u8]| {
        (from..bytes.len().saturating_sub(words.len() - 1))
            .find(|at| bytes[*at..].starts_with(words))
    };
    let (mut at, mut outside, mut streams) = (0, String::new(), Vec::new());
    while let Some(start) = find(at, b"stream") {
        outside.push_str(&String::from_utf8_lossy(&bytes[at..start]));
        let data = start + 6 + if bytes[start + 6] == b'\r' { 2 } else { 1 };
        let end = find(data, b"endstream").expect("the end of a stream");
        let packed = &bytes[data..end];
        streams.push(
            miniz_oxide::inflate::decompress_to_vec_zlib(packed)
                .unwrap_or_else(|_| packed.to_vec()),
        );
        at = end + 9;
    }
    outside.push_str(&String::from_utf8_lossy(&bytes[at..]));
    Pdf { outside, streams }
}

impl Pdf {
    /// The size of each page in points.
    pub fn pages(&self) -> Vec<[f32; 2]> {
        let all = self.whole();
        let sizes = all.split("/MediaBox").skip(1).map(|rest| {
            let inner = rest.split_once('[').unwrap().1.split_once(']').unwrap().0;
            let parts: Vec<f32> = inner
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            [parts[2] - parts[0], parts[3] - parts[1]]
        });
        sizes.collect()
    }

    /// All words of the file, those inside of packed objects too.
    pub fn whole(&self) -> String {
        let inner = self
            .streams
            .iter()
            .map(|s| String::from_utf8_lossy(s).into_owned());
        std::iter::once(self.outside.clone())
            .chain(inner)
            .collect::<Vec<_>>()
            .join("\n")
    }
}
