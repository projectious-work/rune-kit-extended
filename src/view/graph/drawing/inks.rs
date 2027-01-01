//! From the meanings of a drawing to colors and widths of the tokens.

use rune::Color;
use rune_kit::Kit;

use crate::model::drawing::{Area, Dash, Drawing, Ink, Mark, Paint, Stroke, Tone, Weight, arc};
use crate::view::render::{Drawn, Pen};
use crate::view::tokens::{ChartTokens, GraphTokens, blend, contrast};

/// The least contrast of a text.
const LEAST: f32 = 4.5;
/// How far the frame of what is selected stands from it.
const APART: f32 = 4.0;
/// How wide the band behind a selected line is.
const BAND: f32 = 9.0;

/// The colors and widths of one build, and where a point of the drawing is in the pane.
pub(super) struct Inks<P> {
    series: [Color; 5],
    ink: Color,
    quiet: Color,
    faint: Color,
    ground: Color,
    states: [Color; 3],
    /// The widths of the lines, by [`Weight`].
    widths: [f32; Weight::Strong as usize + 1],
    highlight: Color,
    black: Color,
    white: Color,
    scale: f32,
    place: P,
}

impl<P: Fn([f32; 2]) -> [f32; 2]> Inks<P> {
    pub(super) fn new(kit: &Kit, scale: f32, place: P) -> Inks<P> {
        let chart = kit.ext::<ChartTokens>();
        Inks {
            series: chart.series,
            ink: kit.c.text_base,
            quiet: kit.c.text_muted,
            faint: kit.c.border_muted,
            ground: blend(kit.c.bg_base, blend(kit.c.page, kit.c.white)),
            states: [chart.gain, chart.annotation, chart.loss],
            widths: [
                chart.guide_width,
                chart.axis_width,
                chart.outline_width,
                chart.line_width,
                chart.strong_width,
            ],
            highlight: kit.ext::<GraphTokens>().highlight,
            black: kit.c.black,
            white: kit.c.white,
            scale,
            place,
        }
    }

    fn color(&self, tone: Tone) -> Color {
        match tone {
            Tone::Ink => self.ink,
            Tone::Quiet => self.quiet,
            Tone::Faint => self.faint,
            Tone::Ground => self.ground,
            Tone::Series(n) => self.series[n % self.series.len()],
            Tone::Toward { series, ink } => {
                let share = f32::from(ink.min(100)) / 100.0;
                self.color(Tone::Series(series)).mix(self.ink, share)
            }
            Tone::Good => self.states[0],
            Tone::Warning => self.states[1],
            Tone::Bad => self.states[2],
        }
    }

    /// The color of an area.
    fn area(&self, ink: Ink) -> Color {
        let color = self.color(ink.tone);
        if ink.clear {
            color.alpha(color.a * ink.share)
        } else {
            blend(color.alpha(color.a * ink.share), self.ground)
        }
    }

    fn pen(&self, stroke: Stroke) -> Pen {
        Pen {
            color: blend(self.color(stroke.tone), self.ground),
            width: self.widths[stroke.weight as usize] * self.scale,
            dash: stroke.dash,
        }
    }

    fn places(&self, points: &[[f32; 2]]) -> Vec<[f32; 2]> {
        points.iter().map(|p| (self.place)(*p)).collect()
    }

    /// The corners of a rectangle, rounded.
    fn ring([x, y, w, h]: [f32; 4], radius: f32) -> Vec<[f32; 2]> {
        let r = radius;
        if r <= 0.0 {
            return vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        }
        let quarter = |at: [f32; 2], from: f32| arc(at, [r, r], from, from - 90.0);
        [
            quarter([x + r, y + r], 180.0),
            quarter([x + w - r, y + r], 90.0),
            quarter([x + w - r, y + h - r], 0.0),
            quarter([x + r, y + h - r], -90.0),
        ]
        .concat()
    }

    fn closed(&self, rings: &[Vec<[f32; 2]>], paint: Paint, out: &mut Vec<Drawn>) {
        let rings: Vec<_> = rings.iter().map(|ring| self.places(ring)).collect();
        let outline = paint.outline.map(|stroke| self.pen(stroke));
        if let Some(ink) = paint.fill {
            out.push(Drawn::Filled(rings.clone(), self.area(ink)));
        }
        if let Some(pen) = outline {
            out.extend(rings.into_iter().map(|ring| Drawn::Closed(ring, pen)));
        }
    }

    /// Draws everything but texts.
    pub(super) fn mark(&self, mark: &Mark, out: &mut Vec<Drawn>) {
        match mark {
            Mark::Line { points, stroke } => {
                let (points, pen) = (self.places(points), self.pen(*stroke));
                out.push(Drawn::Line(points, pen, stroke.tips, self.ground));
            }
            Mark::Outline { points, paint } => {
                self.closed(std::slice::from_ref(points), *paint, out);
            }
            Mark::Region { rings, paint } => self.closed(rings, *paint, out),
            Mark::Box {
                rect,
                radius,
                paint,
            } => {
                if let Some(ink) = paint.fill {
                    let [x, y] = (self.place)([rect[0], rect[1]]);
                    let own = [x, y, rect[2] * self.scale, rect[3] * self.scale];
                    out.push(Drawn::Round(own, radius * self.scale, self.area(ink)));
                }
                if let Some(stroke) = paint.outline {
                    let ring = self.places(&Inks::<P>::ring(*rect, *radius));
                    out.push(Drawn::Closed(ring, self.pen(stroke)));
                }
            }
            Mark::Text { .. } | Mark::Formula { .. } => {}
        }
    }

    /// Draws what shows that a part is selected; it lies below the drawing.
    pub(super) fn select(&self, area: &Area, out: &mut Vec<Drawn>) {
        // An opaque color: a clear line that crosses itself often takes long to draw.
        let pen = |width: f32, share: f32| Pen {
            color: blend(self.highlight.alpha(self.highlight.a * share), self.ground),
            width,
            dash: Dash::Solid,
        };
        let frame = pen(2.0, 1.0);
        match area {
            Area::Along(points) => {
                let ends = Stroke::default().tips;
                let band = pen(BAND * self.scale.max(0.6), 0.35);
                out.push(Drawn::Line(self.places(points), band, ends, self.ground));
            }
            Area::Region(rings) => {
                let rings = rings.iter().map(|ring| self.places(ring));
                let wide = BAND * self.scale.max(0.6);
                let [_, _, w, h] = area.bounds();
                // A band would fill what is hardly wider than itself.
                let band = if w.min(h) * self.scale < 5.0 * wide {
                    frame
                } else {
                    pen(wide, 0.6)
                };
                out.extend(rings.map(|ring| Drawn::Closed(ring, band)));
            }
            Area::Disc(..) | Area::Rect(_) => {
                let [x, y, w, h] = area.bounds();
                let [x, y] = (self.place)([x, y]);
                let [w, h] = [w, h].map(|v| v * self.scale + 2.0 * APART);
                let radius = match area {
                    Area::Disc(..) => w / 2.0,
                    _ => APART * 2.0,
                };
                let ring = Inks::<P>::ring([x - APART, y - APART, w, h], radius.min(h / 2.0));
                out.push(Drawn::Closed(ring, frame));
            }
        }
    }

    /// The color of a text: the one of its tone where it can be read on what lies below it.
    pub(super) fn letters(
        &self,
        tone: Tone,
        drawing: &Drawing,
        at: usize,
        [x, y, w, h]: [f32; 4],
    ) -> Color {
        let middle = [x + w / 2.0, y + h / 2.0];
        let below = drawing.marks()[..at].iter().rev().find_map(|mark| {
            let (area, paint) = match mark {
                Mark::Box { rect, paint, .. } => (Area::Rect(*rect), paint),
                Mark::Outline { points, paint } => (Area::Region(vec![points.clone()]), paint),
                Mark::Region { rings, paint } => (Area::Region(rings.clone()), paint),
                _ => return None,
            };
            let ink = paint.fill?;
            (area.distance(middle) <= 0.0).then(|| blend(self.area(ink), self.ground))
        });
        let below = below.unwrap_or(self.ground);
        let color = self.color(tone);
        if contrast(color, below) >= LEAST {
            return color;
        }
        let dark = contrast(self.black, below) >= contrast(self.white, below);
        let toward = if dark { self.black } else { self.white };
        let mixed = (1..=20u8).map(|step| color.mix(toward, f32::from(step) / 20.0));
        // A text of the ground on a full color is not mixed: a gray would look like a mistake.
        let mut mixed = mixed.filter(|_| tone != Tone::Ground);
        mixed
            .find(|c| contrast(*c, below) >= LEAST)
            .unwrap_or(toward)
    }
}
