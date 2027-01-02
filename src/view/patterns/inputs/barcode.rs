//! `Barcode`: a QR code or a code of bars to scan (`barcodes`).

use crate::view::tokens::Readable;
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
    module: Option<f32>,
    text: bool,
}

impl<'a> Barcode<'a> {
    /// A barcode with an accessible name, which says what scanning it is good for.
    pub fn new(label: impl Into<String>, code: &'a BarcodeModules) -> Barcode<'a> {
        let bars = code.height() == 1;
        Barcode {
            label: label.into(),
            code,
            module: None,
            text: bars,
        }
    }

    /// The width of a module in points. Whole numbers give the sharpest edges. Without it the
    /// modules are 4 points wide in a square code and 2 in bars, and narrower where the window has
    /// no room for that.
    pub fn module(mut self, points: f32) -> Self {
        if points.is_finite() {
            self.module = Some(points.max(1.0));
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
        let module = self.module.unwrap_or_else(|| fitting(kit, self.code));
        let quiet = self.code.quiet_zone() as f32 * module;
        let width = self.code.width() as f32 * module;
        let height = if self.code.height() == 1 {
            (width * BARS).round()
        } else {
            self.code.height() as f32 * module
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
                    .readable(kit)
                    .font(kit.ty.mono)
                    .color(tokens.ink)
                    .w_full()
                    .min_w(0.0)
                    .align(rune::Align::Center)
                    .wrap_anywhere()
                    .a11y_hidden(),
            );
        }
        out
    }
}

/// The usual width of a module, in steps of half a point less where the window is too narrow, and
/// never below one point.
fn fitting(kit: &Kit, code: &BarcodeModules) -> f32 {
    let usual = if code.height() == 1 {
        MODULE.1
    } else {
        MODULE.0
    };
    let window = rune::memo::window_size().map_or(f32::INFINITY, |(width, _)| width);
    let room = window - 2.0 * measures(kit).size.gutter;
    let count = code.width() + 2 * code.quiet_zone();
    let fits = (room / count as f32 * 2.0).floor() / 2.0;
    fits.clamp(1.0, usual)
}
