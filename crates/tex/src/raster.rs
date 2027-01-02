//! Pictures of pixels within PDF files. They become files that every host can show: JPEG data as
//! it is, everything else as PNG.

use crate::canvas::Objects;
use crate::filter::whole_of;
use crate::function::BitReader;
use crate::pdf_file::{Dict, Value};
use crate::space::{Color, Space};

/// The most pixels of one picture, and of one mask laid over it.
const MOST_PIXELS: usize = 50_000_000;

/// A picture as a file, with whether its mask is in it.
pub(crate) struct Raster {
    pub content: Vec<u8>,
    pub ending: &'static str,
    /// What shows through is not in the file, but in a picture of its own.
    pub mask: Option<Value>,
}

/// The rows of a picture, read from its data.
struct Pixels {
    width: usize,
    height: usize,
    bits: usize,
    parts: usize,
    /// The lowest and highest number of each part.
    limits: Vec<[f64; 2]>,
}

impl Pixels {
    fn read(
        dict: &Dict,
        parts: usize,
        limits: Vec<[f64; 2]>,
        bits: usize,
        objects: &dyn Objects,
    ) -> Option<Pixels> {
        let of = |long, short| {
            let value = objects.entry(dict, long);
            whole_of(&value.or_else(|| objects.entry(dict, short))?)
        };
        let (width, height) = (of("Width", "W")?, of("Height", "H")?);
        let count = width.checked_mul(height)?;
        if count == 0 || count > MOST_PIXELS || !matches!(bits, 1 | 2 | 4 | 8 | 16) {
            return None;
        }
        let decode = objects
            .entry(dict, "Decode")
            .or_else(|| objects.entry(dict, "D"))
            .and_then(|v| v.numbers())
            .filter(|d| d.len() == 2 * parts);
        let limits = decode.map_or(limits, |d| {
            d.as_chunks::<2>().0.iter().map(|d| [d[0], d[1]]).collect()
        });
        Some(Pixels {
            width,
            height,
            bits,
            parts,
            limits,
        })
    }

    /// Calls `each` with the raw numbers of every pixel.
    fn each(&self, data: &[u8], mut each: impl FnMut(&[u32])) {
        let mut bits = BitReader::new(data);
        let mut now = vec![0; self.parts];
        for _ in 0..self.height {
            for _ in 0..self.width {
                for n in &mut now {
                    *n = bits.take(self.bits).unwrap_or(0);
                }
                each(&now);
            }
            bits.align();
        }
    }

    fn scaled(&self, raw: &[u32], out: &mut Vec<f64>) {
        let most = (1_u64 << self.bits) as f64 - 1.0;
        out.clear();
        let parts = raw.iter().zip(&self.limits);
        out.extend(parts.map(|(n, l)| l[0] + f64::from(*n) / most * (l[1] - l[0])));
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a colour is from 0 to 1"
)]
fn byte(n: f32) -> u8 {
    (n * 255.0).round() as u8
}

/// A picture from its dictionary and its data, where `fill` is the colour for stencils.
pub(crate) fn raster(
    dict: &Dict,
    (data, packed): (Vec<u8>, Option<String>),
    fill: Color,
    resources: &Dict,
    objects: &dyn Objects,
) -> Option<Raster> {
    let entry = |long, short| {
        let value = objects.entry(dict, long);
        value.or_else(|| objects.entry(dict, short))
    };
    let mask = dict.get("SMask").or(dict.get("Mask")).cloned();
    if let Some(packed) = packed {
        // Any other way of packing is for the host to know, and only JPEG is a file by itself.
        return matches!(packed.as_str(), "DCTDecode" | "DCT").then_some(Raster {
            content: data,
            ending: "jpg",
            mask: mask.filter(|m| matches!(m, Value::Ref(_))),
        });
    }
    let is_stencil = entry("ImageMask", "IM") == Some(Value::Word("true".to_string()));
    let space = dict.get("ColorSpace").or(dict.get("CS"));
    let space = match space {
        Some(s) if !is_stencil => Space::read(s, resources, objects)?,
        _ => Space::Plain(1),
    };
    let bits = entry("BitsPerComponent", "BPC").and_then(|v| v.number());
    let bits = match bits {
        Some(b) if !is_stencil => [1, 2, 4, 8, 16].into_iter().find(|n| *n as f64 == b)?,
        _ => 1,
    };
    let pixels = Pixels::read(dict, space.parts(), space.limits(bits), bits, objects)?;
    let mut out = Vec::with_capacity(pixels.width * pixels.height * 4);
    let mut parts = Vec::new();
    if is_stencil {
        let [r, g, b] = fill.map(byte);
        pixels.each(&data, |raw| {
            pixels.scaled(raw, &mut parts);
            out.extend([r, g, b, if parts[0] < 0.5 { 255 } else { 0 }]);
        });
    } else {
        // Colours that are to be left out, as the lowest and highest number of each part.
        let hidden = mask.as_ref().and_then(Value::numbers);
        let hidden = hidden.filter(|h| h.len() == 2 * pixels.parts);
        let mut last: Option<(Vec<u32>, [u8; 4])> = None;
        pixels.each(&data, |raw| {
            if let Some((same, color)) = &last
                && same == raw
            {
                out.extend(color);
                return;
            }
            pixels.scaled(raw, &mut parts);
            let [r, g, b] = space.color(&parts).unwrap_or_default().map(byte);
            let is_hidden = hidden.as_ref().is_some_and(|h| {
                let mut pairs = raw.iter().zip(h.as_chunks::<2>().0);
                pairs.all(|(n, h)| (h[0]..=h[1]).contains(&f64::from(*n)))
            });
            let color = [r, g, b, if is_hidden { 0 } else { 255 }];
            out.extend(color);
            last = Some((raw.to_vec(), color));
        });
    }
    let mut rest = mask.filter(|m| matches!(m, Value::Ref(_)));
    if let Some(Value::Ref(n)) = rest
        && let Some((width, height, alpha)) = alpha(n, objects)
    {
        out = with_alpha((pixels.width, pixels.height, out), (width, height, &alpha))?;
        rest = None;
        let (width, height) = (pixels.width.max(width), pixels.height.max(height));
        return Some(Raster {
            content: png(width, height, &out)?,
            ending: "png",
            mask: rest,
        });
    }
    Some(Raster {
        content: png(pixels.width, pixels.height, &out)?,
        ending: "png",
        mask: rest,
    })
}

/// How much shows of each pixel, from a picture that masks another.
fn alpha(number: i32, objects: &dyn Objects) -> Option<(usize, usize, Vec<u8>)> {
    let dict = objects.value(number)?;
    let dict = dict.dict()?;
    let (data, packed) = objects.stream(number)?;
    if packed.is_some() {
        return None;
    }
    let is_stencil = objects.entry(dict, "ImageMask") == Some(Value::Word("true".to_string()));
    let bits = if is_stencil {
        1
    } else {
        objects
            .entry(dict, "BitsPerComponent")
            .and_then(|v| whole_of(&v))
            .unwrap_or(8)
    };
    let pixels = Pixels::read(dict, 1, vec![[0.0, 1.0]], bits, objects)?;
    let mut out = Vec::with_capacity(pixels.width * pixels.height);
    let mut parts = Vec::new();
    pixels.each(&data, |raw| {
        pixels.scaled(raw, &mut parts);
        #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
        let share = parts[0].clamp(0.0, 1.0) as f32;
        out.push(byte(if is_stencil { 1.0 - share } else { share }));
    });
    Some((pixels.width, pixels.height, out))
}

type Colored = (usize, usize, Vec<u8>);

/// Puts a mask into a picture; the larger one of both gives the size in each direction.
fn with_alpha((w, h, colors): Colored, (mw, mh, alpha): (usize, usize, &[u8])) -> Option<Vec<u8>> {
    if (w, h) == (mw, mh) {
        let mut colors = colors;
        for (color, a) in colors.as_chunks_mut::<4>().0.iter_mut().zip(alpha) {
            color[3] = *a;
        }
        return Some(colors);
    }
    let (width, height) = (w.max(mw), h.max(mh));
    if width.checked_mul(height)? > MOST_PIXELS {
        return None;
    }
    let mut out = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let from = (y * h / height * w + x * w / width) * 4;
            out.extend_from_slice(colors.get(from..from + 3)?);
            out.push(*alpha.get(y * mh / height * mw + x * mw / width)?);
        }
    }
    Some(out)
}

/// A PNG file of pixels with red, green, blue and how much shows.
fn png(width: usize, height: usize, pixels: &[u8]) -> Option<Vec<u8>> {
    let mut out = b"\x89PNG\r\n\x1A\n".to_vec();
    let mut head = Vec::new();
    head.extend(u32::try_from(width).ok()?.to_be_bytes());
    head.extend(u32::try_from(height).ok()?.to_be_bytes());
    head.extend([8, 6, 0, 0, 0]);
    part(&mut out, b"IHDR", &head)?;
    // The rows are stored as they are: the file lives only until the host has read it.
    let mut rows = Vec::with_capacity(pixels.len() + height);
    for row in pixels.chunks(width * 4) {
        rows.push(0);
        rows.extend_from_slice(row);
    }
    let mut data = vec![0x78, 0x01];
    let count = rows.len().div_ceil(65_535);
    for (i, block) in rows.chunks(65_535).enumerate() {
        data.push(u8::from(i + 1 == count));
        let length = u16::try_from(block.len()).ok()?;
        data.extend(length.to_le_bytes());
        data.extend((!length).to_le_bytes());
        data.extend_from_slice(block);
    }
    let (mut a, mut b) = (1_u32, 0_u32);
    for part in rows.chunks(5000) {
        for n in part {
            a += u32::from(*n);
            b += a;
        }
        a %= 65_521;
        b %= 65_521;
    }
    data.extend((b << 16 | a).to_be_bytes());
    part(&mut out, b"IDAT", &data)?;
    part(&mut out, b"IEND", &[])?;
    Some(out)
}

fn part(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) -> Option<()> {
    out.extend(u32::try_from(data.len()).ok()?.to_be_bytes());
    let from = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut table = [0_u32; 256];
    for (n, t) in (0_u32..).zip(&mut table) {
        *t = (0..8).fold(n, |c, _| {
            if c & 1 == 1 {
                0xEDB8_8320 ^ c >> 1
            } else {
                c >> 1
            }
        });
    }
    let sum = out[from..].iter().fold(u32::MAX, |c, b| {
        table[((c ^ u32::from(*b)) & 255) as usize] ^ c >> 8
    });
    out.extend((!sum).to_be_bytes());
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_file::read_dict;

    struct None_;
    impl Objects for None_ {
        fn value(&self, _: i32) -> Option<Value> {
            None
        }
        fn data(&self, _: i32) -> Option<Vec<u8>> {
            None
        }
    }

    #[test]
    fn a_picture_becomes_a_png_file() {
        let dict = read_dict("/Width 2/Height 2/BitsPerComponent 1/ColorSpace/DeviceGray");
        let data = (vec![0x40, 0x80], None);
        let made = raster(&dict, data, [0.0; 3], &Dict::default(), &None_).unwrap();
        assert_eq!(crate::image::pixels(&made.content).unwrap().0, 2);
        let find = made.content.windows(4).position(|w| w == b"IDAT").unwrap();
        let rows = crate::inflate::inflate(&made.content[find + 4..], 1000);
        let (black, white) = ([0, 0, 0, 255], [255; 4]);
        let expected: Vec<u8> = [&[0][..], &black, &white, &[0], &white, &black].concat();
        assert_eq!(rows, expected);
        // The sum of the empty last part is known.
        assert!(made.content.ends_with(b"IEND\xAE\x42\x60\x82"));
    }
}
