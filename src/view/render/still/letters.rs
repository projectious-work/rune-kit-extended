//! Text as the areas of its letters.

use rune::Color;
use rune::el::{Align, Elide, TextSpec};
use rune::text::{Alignment, BrokenParagraph, PositionedItem, TextSystem};
use rune_font::{F2Dot14, FontRef, GlyphId, GlyphScratch, OutlineSink};

use super::{Move, ink};
use crate::model::export::{Item, Way, rounded};

/// How far a letter leans that has no slanted form of its own, as Rune draws it.
const LEAN: f32 = 0.212_556_57;
/// How wide the line around a letter is that has no bold form of its own, in its size.
const BOLDER: f32 = 1.0 / 24.0;
/// How much wider than its room a line may be, in pixels, before Rune breaks it.
const SLACK: f32 = 1.0 / 256.0;

/// Rune's text engine with the fonts of the app, and the room its reader needs.
pub(super) struct Letters {
    engine: TextSystem,
    scratch: GlyphScratch,
}

/// Collects the lines of one letter, which a font counts upwards.
struct Outline<'a> {
    path: &'a mut Vec<Way>,
    at: [f32; 2],
    /// Pixels of the text for a unit of the font, and points of the drawing for a pixel.
    size: f32,
    lean: f32,
    place: Move,
}

impl Outline<'_> {
    fn point(&self, x: f32, y: f32) -> [f32; 2] {
        let (x, y) = (x * self.size, y * self.size);
        (self.place).point([self.at[0] + x + y * self.lean, self.at[1] - y])
    }
}

impl OutlineSink for Outline<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.push(Way::Move(self.point(x, y)));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.push(Way::Line(self.point(x, y)));
    }
    fn quad_to(&mut self, ax: f32, ay: f32, x: f32, y: f32) {
        let way = Way::Quad(self.point(ax, ay), self.point(x, y));
        self.path.push(way);
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        let way = Way::Cubic(self.point(ax, ay), self.point(bx, by), self.point(x, y));
        self.path.push(way);
    }
    fn close(&mut self) {
        self.path.push(Way::Close);
    }
}

impl Letters {
    pub(super) fn new() -> Letters {
        Letters {
            engine: TextSystem::for_child_surface(),
            scratch: GlyphScratch::new(),
        }
    }

    /// Adds the text of an element that lies in `rect`, with this room at its edges, at the scale of
    /// the window. `false` if a letter has no lines, as a colored sign.
    pub(super) fn draw(
        &mut self,
        spec: &TextSpec,
        rect: [f32; 4],
        inset: [f32; 4],
        (place, scale, share): (Move, f32, f32),
        out: &mut Vec<Item>,
    ) -> bool {
        // What the window draws in place of a part of the text, as a formula instead of its source.
        let projected = spec.has_display_projection().then(|| {
            let mut spec = spec.clone();
            spec.apply_case();
            spec
        });
        let spec = projected.as_ref().unwrap_or(spec);
        let (left, top) = (rect[0] + inset[0], rect[1] + inset[1]);
        let wide = (rect[2] - inset[0] - inset[2]).max(0.0);
        let high = (rect[3] - inset[1] - inset[3]).max(0.0);
        let content = spec.content.as_str();
        let room = wide * scale + SLACK;
        let shown = self.shown(spec, content, scale, room);
        let layout = self.layout(spec, &shown, scale, room);
        let height = layout.lines().last().map_or(0.0, |line| line.bottom()) / scale;
        let spare = (high - height).max(0.0);
        let down = match spec.cold.align_y {
            Align::Center => spare / 2.0,
            Align::End => spare,
            _ => 0.0,
        };
        let text = layout.full_width() / scale;
        let right = match spec.align {
            _ if spec.wrap => 0.0,
            Align::Center => (wide - text) / 2.0,
            Align::End => wide - text,
            _ => 0.0,
        };
        // A letter that is wider than its room ends at the edge.
        let cut = spec.truncate && !spec.wrap && layout.full_width() > room + 0.5;
        if cut {
            let edge = place.rect([left, rect[1], wide, rect[3]]);
            out.push(Item::Clip(rounded(edge, [0.0; 4])));
        }
        // From pixels of the text to the drawing.
        let place = Move {
            by: place.by / scale,
            to: place.point([left + right, top + down]),
        };
        let whole = self.glyphs(&layout, spec, &shown, (place, share), out);
        if cut {
            out.push(Item::Release);
        }
        whole
    }

    fn layout(
        &mut self,
        spec: &TextSpec,
        text: &str,
        scale: f32,
        room: f32,
    ) -> std::rc::Rc<BrokenParagraph> {
        let align = match spec.align {
            _ if spec.wrap && spec.justify => Alignment::Justify,
            Align::Center if spec.wrap => Alignment::Center,
            Align::End if spec.wrap => Alignment::End,
            _ => Alignment::Start,
        };
        let input = spec.as_text_input_for(text, scale, false);
        (self.engine).layout_for_spec(&input, scale, spec.wrap.then_some(room), align)
    }

    /// What of the text has room: all of it, or a part with three points for the rest.
    fn shown(&mut self, spec: &TextSpec, text: &str, scale: f32, room: f32) -> String {
        let most = if spec.max_lines == 0 {
            usize::MAX
        } else {
            spec.max_lines as usize
        };
        if !spec.truncate && !spec.truncate_fade && most == usize::MAX {
            return text.to_owned();
        }
        let mut fits = |text: &str| {
            let layout = self.layout(spec, text, scale, room);
            if spec.wrap {
                layout.lines().len() <= most
            } else {
                layout.full_width() <= room + 0.5
            }
        };
        if fits(text) {
            return text.to_owned();
        }
        let ends: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
        let cut = |keep: usize| {
            let at = |n: usize| ends.get(n).copied().unwrap_or(text.len());
            match spec.elide() {
                Elide::End => format!("{}…", text[..at(keep)].trim_end()),
                Elide::Head => format!("…{}", &text[at(ends.len() - keep)..]),
                Elide::Middle => {
                    let tail = at(ends.len() - keep / 2);
                    format!("{}…{}", &text[..at(keep - keep / 2)], &text[tail..])
                }
            }
        };
        // At its end Rune cuts no text to nothing: the first letter stays, and one alone is not cut.
        let least = usize::from(spec.elide() == Elide::End && !spec.wrap && room > SLACK);
        if ends.len() <= least {
            return text.to_owned();
        }
        let (mut low, mut high) = (least, ends.len());
        while low + 1 < high {
            let middle = usize::midpoint(low, high);
            if fits(&cut(middle)) {
                low = middle;
            } else {
                high = middle;
            }
        }
        cut(low)
    }

    fn glyphs(
        &mut self,
        layout: &BrokenParagraph,
        spec: &TextSpec,
        text: &str,
        (place, share): (Move, f32),
        out: &mut Vec<Item>,
    ) -> bool {
        let mut whole = true;
        for line in layout.lines() {
            for item in line.items() {
                // The room of an element among the letters. The element draws itself.
                let PositionedItem::GlyphRun(run) = item else {
                    continue;
                };
                let face = run.face();
                let font = FontRef::from_index(face.blob.as_ref(), face.index);
                let Some((font, head)) = font.ok().and_then(|f| Some((f, f.head().ok()?))) else {
                    whole = false;
                    continue;
                };
                let turned = run.run();
                let coords: Vec<F2Dot14> = (turned.normalized_coords().iter())
                    .map(|c| F2Dot14::from_raw(*c))
                    .collect();
                let mut path = Vec::new();
                let mut glyphs = run.positioned_glyphs();
                while let Some((x, glyph)) = glyphs.next_with_pen() {
                    let before = path.len();
                    let mut outline = Outline {
                        path: &mut path,
                        at: [x + glyph.x + run.mono_shift_px(), run.baseline() + glyph.y],
                        size: turned.font_size() / f32::from(head.units_per_em),
                        lean: if face.synthesis.skew().is_some() {
                            LEAN
                        } else {
                            0.0
                        },
                        place,
                    };
                    let done = u16::try_from(glyph.id).is_ok_and(|id| {
                        let id = GlyphId::new(id);
                        font.outline_glyph(id, &coords, &mut self.scratch, &mut outline)
                            .is_ok()
                    });
                    // A space has no lines either, but then Rune gives it a width alone.
                    let blank = path.len() == before && colored(&font);
                    whole &= done && !blank;
                }
                if path.is_empty() {
                    continue;
                }
                let bytes = run.text_range();
                let color = color_at(spec, bytes.start).unwrap_or(spec.color);
                let color = ink(color, share);
                if run.synth_bold() {
                    out.push(Item::Stroke {
                        path: path.clone(),
                        stroke: crate::model::export::Stroke {
                            width: turned.font_size() * BOLDER * place.by,
                            end: crate::model::export::End::Round,
                            dashes: Vec::new(),
                        },
                        ink: color,
                    });
                }
                out.push(Item::Fill {
                    path,
                    even_odd: false,
                    ink: color,
                    says: text.get(bytes).map(str::to_owned),
                });
            }
        }
        whole
    }
}

/// Whether the font has signs in colors of their own.
fn colored(font: &FontRef<'_>) -> bool {
    let has = |tag| font.table_record(tag).is_some();
    [*b"COLR", *b"sbix", *b"CBDT", *b"SVG "]
        .iter()
        .any(|tag| has(rune_font::Tag::new(*tag)))
}

/// The color that a part of the text has of its own at this byte.
fn color_at(spec: &TextSpec, byte: usize) -> Option<Color> {
    let inside = |span: &&rune::text::Span| {
        (span.start as usize..span.end as usize).contains(&byte) && span.color.is_some()
    };
    spec.spans.iter().rfind(inside)?.color
}
