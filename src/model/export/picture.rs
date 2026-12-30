//! Pictures as PNG (`chart-export`).

use crate::model::base::ModelError;

/// The most pixels of a picture: a page of A3 at 300 dots per inch has 17 million.
const MOST_PIXELS: usize = 100_000_000;
/// How far apart two shades, of 255, look the same.
const ALIKE: u8 = 3;
/// How hard the pixels are compressed, of 10 levels.
pub(super) const LEVEL: u8 = 6;

/// A picture in memory: rows from the top, four bytes for each pixel (red, green, blue, opacity) in
/// the color space sRGB, the colors not multiplied by the opacity.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl std::fmt::Debug for Picture {
    /// The size alone: a picture shows data of the host (`RKA-060`).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Picture({} × {})", self.width, self.height)
    }
}

impl Picture {
    /// The picture of these pixels.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] without a pixel, beyond 100 million of them, and if there are
    /// more or fewer bytes than the size needs.
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Picture, ModelError> {
        let count = (width as usize).checked_mul(height as usize);
        let fits = count.is_some_and(|n| (1..=MOST_PIXELS).contains(&n) && n * 4 == pixels.len());
        if !fits {
            return Err(ModelError::LimitExceeded {
                limit: "picture_pixels",
            });
        }
        Ok(Picture {
            width,
            height,
            pixels,
        })
    }

    /// The pixels from one corner up to another, if there are any.
    pub(crate) fn part(&self, from: [u32; 2], to: [u32; 2]) -> Option<Picture> {
        let to = [to[0].min(self.width), to[1].min(self.height)];
        let size = [to[0].checked_sub(from[0])?, to[1].checked_sub(from[1])?];
        let (row, start) = (self.width as usize * 4, from[0] as usize * 4);
        let rows = self.pixels.chunks_exact(row);
        let rows = rows.skip(from[1] as usize).take(size[1] as usize);
        let pixels = rows.flat_map(|r| &r[start..start + size[0] as usize * 4]);
        Picture::new(size[0], size[1], pixels.copied().collect()).ok()
    }

    /// The smallest rectangle outside of which no eye tells a pixel from the first one: its upper left
    /// corner and the one after its last pixel. `None` where all are the same.
    pub(crate) fn content(&self) -> Option<[[u32; 2]; 2]> {
        let ground: [u8; 4] = *self.pixels.first_chunk()?;
        let (pixels, _) = self.pixels.as_chunks::<4>();
        let (mut from, mut to) = ([u32::MAX; 2], [0; 2]);
        for (y, row) in (0..).zip(pixels.chunks_exact(self.width as usize)) {
            let differs = |p: &[u8; 4]| p.iter().zip(ground).any(|(a, b)| a.abs_diff(b) > ALIKE);
            let Some(first) = row.iter().position(differs) else {
                continue;
            };
            let last = row.iter().rposition(differs).unwrap_or(first);
            from = [from[0].min(first as u32), from[1].min(y)];
            to = [to[0].max(last as u32 + 1), y + 1];
        }
        (to[0] > 0).then_some([from, to])
    }

    /// The pixels of a row.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The rows.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The bytes, four for each pixel.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// The bytes of a PNG file. `per_point` is how many pixels stand for one point of the screen,
    /// of which an inch has 96; programs take the size of the picture in a document from it.
    ///
    /// It takes a while for a large picture, so a host may call it on a thread of its own.
    pub fn png(&self, per_point: f32) -> Vec<u8> {
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut head = Vec::new();
        head.extend(self.width.to_be_bytes());
        head.extend(self.height.to_be_bytes());
        // 8 bits, color with opacity, and no other choice.
        head.extend([8, 6, 0, 0, 0]);
        chunk(&mut out, *b"IHDR", &head);
        chunk(&mut out, *b"sRGB", &[0]);
        let per_meter = (f64::from(per_point) * 96.0 / 0.0254).round();
        if (1.0..1e9).contains(&per_meter) {
            let mut size = Vec::new();
            size.extend((per_meter as u32).to_be_bytes());
            size.extend((per_meter as u32).to_be_bytes());
            size.push(1);
            chunk(&mut out, *b"pHYs", &size);
        }
        let row = self.width as usize * 4;
        let mut lines = Vec::with_capacity(self.pixels.len() + self.height as usize);
        for (at, line) in self.pixels.chunks_exact(row).enumerate() {
            if at == 0 {
                lines.push(0);
                lines.extend(line);
            } else {
                // The difference to the row above, which is nothing on even ground.
                let above = &self.pixels[(at - 1) * row..at * row];
                lines.push(2);
                lines.extend(line.iter().zip(above).map(|(a, b)| a.wrapping_sub(*b)));
            }
        }
        let packed = miniz_oxide::deflate::compress_to_vec_zlib(&lines, LEVEL);
        chunk(&mut out, *b"IDAT", &packed);
        chunk(&mut out, *b"IEND", &[]);
        out
    }

    /// The pixels on white paper, without opacity: one byte for each where all are gray, else
    /// three.
    pub(super) fn on_paper(&self) -> (bool, Vec<u8>) {
        let on_white = |c: u8, a: u8| {
            let (c, a) = (u32::from(c), u32::from(a));
            ((c * a + 255 * (255 - a) + 127) / 255) as u8
        };
        let (pixels, _) = self.pixels.as_chunks::<4>();
        let gray = pixels
            .iter()
            .all(|[r, g, b, a]| *a == 0 || (r == g && g == b));
        let mut out = Vec::with_capacity(pixels.len() * if gray { 1 } else { 3 });
        for &[r, g, b, a] in pixels {
            out.push(on_white(r, a));
            if !gray {
                out.extend([on_white(g, a), on_white(b, a)]);
            }
        }
        (gray, out)
    }
}

fn chunk(out: &mut Vec<u8>, name: [u8; 4], data: &[u8]) {
    // A picture has at most 400 MB, so its length fits.
    out.extend((data.len() as u32).to_be_bytes());
    out.extend(name);
    out.extend(data);
    out.extend(super::crc32(&[&name, data]).to_be_bytes());
}

#[cfg(test)]
mod tests {
    use super::Picture;
    use crate::model::base::ModelError;

    #[test]
    fn che010_a_picture_has_the_bytes_of_its_size() {
        let wrong = Err(ModelError::LimitExceeded {
            limit: "picture_pixels",
        });
        assert_eq!(Picture::new(2, 1, vec![0; 7]), wrong);
        assert_eq!(Picture::new(0, 1, vec![]), wrong);
        assert_eq!(Picture::new(u32::MAX, u32::MAX, vec![]), wrong);
        let picture = Picture::new(2, 1, vec![7; 8]).unwrap();
        assert_eq!(format!("{picture:?}"), "Picture(2 × 1)");
    }

    #[test]
    fn che011_the_png_holds_every_pixel() {
        let pixels: Vec<u8> = (0..3 * 5 * 4).map(|i| (i * 7) as u8).collect();
        let png = Picture::new(3, 5, pixels.clone()).unwrap().png(2.0);
        // Read the chunks back.
        let mut at = 8;
        let mut lines = Vec::new();
        let mut names = Vec::new();
        while at < png.len() {
            let length = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let name = String::from_utf8(png[at + 4..at + 8].to_vec()).unwrap();
            let data = &png[at + 8..at + 8 + length];
            if name == "IDAT" {
                lines = miniz_oxide::inflate::decompress_to_vec_zlib(data).unwrap();
            }
            if name == "pHYs" {
                assert_eq!(data[..4], 7559_u32.to_be_bytes());
            }
            names.push(name);
            at += 12 + length;
        }
        assert_eq!(names, ["IHDR", "sRGB", "pHYs", "IDAT", "IEND"]);
        let mut back: Vec<u8> = Vec::new();
        for line in lines.chunks(13) {
            let above = back.len().checked_sub(12);
            for (i, b) in line[1..].iter().enumerate() {
                let add = match (line[0], above) {
                    (2, Some(above)) => back[above + i],
                    _ => 0,
                };
                back.push(b.wrapping_add(add));
            }
        }
        assert_eq!(back, pixels);
    }

    #[test]
    fn prt030_clear_pixels_are_paper() {
        let gray = Picture::new(2, 1, vec![0, 0, 0, 255, 9, 8, 7, 0]).unwrap();
        assert_eq!(gray.on_paper(), (true, vec![0, 255]));
        let color = Picture::new(1, 1, vec![255, 0, 0, 51]).unwrap();
        assert_eq!(color.on_paper(), (false, vec![255, 204, 204]));
    }
}
