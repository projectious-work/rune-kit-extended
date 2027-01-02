//! Finds out how large the picture of a file is.

use crate::arith::{Scaled, UNITY};

/// How large a picture is by itself.
pub(crate) struct Size {
    pub width: Scaled,
    pub height: Scaled,
    /// What its sides are to each other. For pictures of pixels these are the pixels, even where
    /// those are not square.
    pub shape: (i64, i64),
    pub pages: i32,
}

/// Picks a page of a document with pages.
pub(crate) fn page(sizes: &[Option<(i32, i32)>], number: i32) -> Option<Size> {
    let index = usize::try_from(number).ok().and_then(|n| n.checked_sub(1));
    let size = index.and_then(|i| sizes.get(i)).or(sizes.first());
    let (width, height) = (*size?)?;
    Some(Size {
        width,
        height,
        shape: (i64::from(width), i64::from(height)),
        pages: i32::try_from(sizes.len()).unwrap_or(i32::MAX),
    })
}

/// Reads how large a picture of pixels is.
pub(crate) fn size(content: &[u8], resolution: i32) -> Option<Size> {
    let (width, height, density) = pixels(content)?;
    let density = match density {
        Some(d) if d.0 > 0.0 && d.1 > 0.0 => d,
        _ => {
            let own = f64::from(if resolution > 0 { resolution } else { 72 });
            (own, own)
        }
    };
    let points = |n: u32, per_inch: f64| {
        let size = f64::from(n) * 72.27 / per_inch * f64::from(UNITY);
        #[expect(clippy::cast_possible_truncation, reason = "it is compared first")]
        (size < f64::from(crate::arith::MAX_DIMEN)).then_some(size.round() as i32)
    };
    Some(Size {
        width: points(width, density.0)?,
        height: points(height, density.1)?,
        shape: (i64::from(width), i64::from(height)),
        pages: 1,
    })
}

type Pixels = (u32, u32, Option<(f64, f64)>);

/// Width and height in pixels, and the pixels of an inch if the file tells them.
pub(crate) fn pixels(content: &[u8]) -> Option<Pixels> {
    if content.starts_with(b"\x89PNG\r\n\x1A\n") {
        return png(content);
    }
    if content.starts_with(&[0xFF, 0xD8]) {
        return jpeg(content);
    }
    None
}

fn long(content: &[u8], at: usize) -> Option<u32> {
    let bytes = content.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

fn short(content: &[u8], at: usize) -> Option<u32> {
    let bytes = content.get(at..at.checked_add(2)?)?;
    Some(u32::from(u16::from_be_bytes(bytes.try_into().ok()?)))
}

fn png(content: &[u8]) -> Option<Pixels> {
    let (width, height) = (long(content, 16)?, long(content, 20)?);
    let mut density = None;
    let mut at = 8_usize;
    while let Some(length) = long(content, at) {
        let kind = content.get(at + 4..at + 8)?;
        if kind == b"IDAT" {
            break;
        }
        if kind == b"pHYs" && content.get(at + 16) == Some(&1) {
            let per_inch = |n: u32| (f64::from(n) * 0.0254).round();
            density = Some((
                per_inch(long(content, at + 8)?),
                per_inch(long(content, at + 12)?),
            ));
        }
        at = at.checked_add(length as usize)?.checked_add(12)?;
    }
    Some((width, height, density))
}

fn jpeg(content: &[u8]) -> Option<Pixels> {
    let mut density = None;
    let mut at = 2_usize;
    loop {
        if *content.get(at)? != 0xFF {
            return None;
        }
        let kind = *content.get(at + 1)?;
        if kind == 0xFF {
            at += 1;
            continue;
        }
        if matches!(kind, 0x01 | 0xD0..=0xD8) {
            at += 2;
            continue;
        }
        let length = short(content, at + 2)?;
        if kind == 0xE0 && content.get(at + 4..at + 9) == Some(b"JFIF\0") {
            let size = (
                f64::from(short(content, at + 12)?),
                f64::from(short(content, at + 14)?),
            );
            density = match content.get(at + 11) {
                Some(1) => Some(size),
                // pdfTeX takes whole pixels of an inch.
                Some(2) => Some(((size.0 * 2.54).trunc(), (size.1 * 2.54).trunc())),
                _ => None,
            };
        }
        if matches!(kind, 0xC0..=0xCF) && !matches!(kind, 0xC4 | 0xC8 | 0xCC) {
            return Some((short(content, at + 7)?, short(content, at + 5)?, density));
        }
        at = at.checked_add(2)?.checked_add(length as usize)?;
    }
}
