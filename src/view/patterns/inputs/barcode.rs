//! `Barcode`: a QR code or a code of bars to scan (`barcodes`).

use rune::{El, col, text};
use rune_kit::Kit;

use crate::model::form::BarcodeModules;
use crate::view::render::modules;
use crate::view::tokens::{CodeTokens, measures};

/// The width of a module of a square code and of a code of bars, in points. A phone reads both
/// from a screen at arm's length.
const MODULE: (f32, f32) = (4.0, 2.0);
/// The height of the bars as a share of the width of the code.
const BARS: f32 = 0.35;

/// A barcode, dark on light in every theme. The text of a code of bars stands below it.
///
/// ```
/// # use rune_kit_extended::model::form::{QrLevel, qr_code};
/// # use rune_kit_extended::view::patterns::Barcode;
/// # use rune_kit_extended::rune_kit::Kit;
/// let code = qr_code("https://example.com/t/4711", QrLevel::Medium)?;
/// let element = Barcode::new("Ticket 4711", &code).build(&Kit::neutral(true));
/// # Ok::<(), rune_kit_extended::model::form::CodeError>(())
/// ```
#[must_use = "build gives the element"]
pub struct Barcode<'a> {
    label: String,
    code: &'a BarcodeModules,
    module: f32,
    text: bool,
}

impl<'a> Barcode<'a> {
    /// A barcode with an accessible name, which says what scanning it is good for.
    pub fn new(label: impl Into<String>, code: &'a BarcodeModules) -> Barcode<'a> {
        let bars = code.height() == 1;
        Barcode {
            label: label.into(),
            code,
            module: if bars { MODULE.1 } else { MODULE.0 },
            text: bars,
        }
    }

    /// The width of a module in points. Whole numbers give the sharpest edges.
    pub fn module(mut self, points: f32) -> Self {
        if points.is_finite() {
            self.module = points.max(1.0);
        }
        self
    }

    /// Whether the text stands below the code.
    pub fn text(mut self, shown: bool) -> Self {
        self.text = shown;
        self
    }

    /// The element, as large as its modules and the quiet zone around them.
    pub fn build(self, kit: &Kit) -> El {
        let tokens = kit.ext::<CodeTokens>();
        let quiet = self.code.quiet_zone() as f32 * self.module;
        let width = self.code.width() as f32 * self.module;
        let height = if self.code.height() == 1 {
            (width * BARS).round()
        } else {
            self.code.height() as f32 * self.module
        };
        let rects = self.code.rects();
        let drawn = modules(rects, self.code.width(), self.code.height(), tokens.ink);
        let mut out = col()
            .role("img")
            .label(self.label)
            .w(width + 2.0 * quiet)
            .items_center()
            .gap(measures(kit).space.control)
            .padding(quiet)
            .fill(tokens.paper)
            .child(col().w(width).h(height).child(drawn));
        if self.text {
            out = out.child(
                text(self.code.text().to_owned())
                    .font(kit.ty.mono)
                    .color(tokens.ink)
                    .wrap()
                    .a11y_hidden(),
            );
        }
        out
    }
}
