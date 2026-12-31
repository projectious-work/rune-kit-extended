//! Barcodes: texts as a pattern of dark and light modules that a scanner reads (`barcodes`).
//!
//! [`qr_code`] makes QR codes (ISO/IEC 18004, model 2), [`linear_code`] the usual codes of bars.

use std::fmt;

use thiserror::Error;

mod linear;
mod qr;

pub use linear::{LinearKind, linear_code};
pub use qr::{QrLevel, qr_code};

/// Why a text is no barcode.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum CodeError {
    /// There is nothing to encode.
    #[error("the text is empty")]
    Empty,
    /// The text does not fit into the largest code of its kind.
    #[error("the text is too long for this code")]
    TooLong,
    /// The code cannot hold the letter.
    #[error("the code cannot hold the letter at index {index}")]
    Letter {
        /// Its place among the letters.
        index: usize,
    },
    /// An article number has another count of digits.
    #[error("the code needs {digits} digits with its check digit")]
    Digits {
        /// How many it needs with the check digit.
        digits: usize,
    },
    /// The last digit of an article number does not match the others.
    #[error("the check digit does not match")]
    CheckDigit,
}

/// The modules of a barcode. Its debug output does not contain the text.
#[derive(Clone, PartialEq, Eq)]
pub struct BarcodeModules {
    width: usize,
    height: usize,
    quiet: usize,
    dark: Vec<bool>,
    text: String,
}

impl fmt::Debug for BarcodeModules {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BarcodeModules")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

impl BarcodeModules {
    /// How many modules stand beside each other, without the quiet zone.
    pub fn width(&self) -> usize {
        self.width
    }

    /// How many modules stand below each other: 1 for a code of bars, which is drawn as high as
    /// its place.
    pub fn height(&self) -> usize {
        self.height
    }

    /// The modules that must stay light around the code.
    pub fn quiet_zone(&self) -> usize {
        self.quiet
    }

    /// The text as it is written below the code, with the check digit of an article number.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether a module is dark. Outside the code all are light.
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        x < self.width && self.dark.get(y * self.width + x).copied().unwrap_or(false)
    }

    /// The dark modules as rectangles `[x, y, width, height]` that do not overlap: runs beside
    /// each other are joined, and equal runs below each other too.
    pub fn rects(&self) -> Vec<[usize; 4]> {
        let mut out: Vec<[usize; 4]> = Vec::new();
        // The rectangles that end at the row above, by their place in `out`.
        let mut open: Vec<usize> = Vec::new();
        for y in 0..self.height {
            let mut now = Vec::new();
            let mut x = 0;
            while x < self.width {
                if !self.is_dark(x, y) {
                    x += 1;
                    continue;
                }
                let from = x;
                while self.is_dark(x, y) {
                    x += 1;
                }
                let above = open
                    .iter()
                    .find(|&&at| out[at][0] == from && out[at][2] == x - from);
                let at = if let Some(&at) = above {
                    out[at][3] += 1;
                    at
                } else {
                    out.push([from, y, x - from, 1]);
                    out.len() - 1
                };
                now.push(at);
            }
            open = now;
        }
        out
    }
}

#[cfg(test)]
#[path = "code/tests.rs"]
// A test may stop at a value that is not there.
#[allow(clippy::unwrap_used)]
mod tests;
