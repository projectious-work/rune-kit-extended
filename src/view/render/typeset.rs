//! The drawing of a page that a TeX engine set.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use rune::shape::{FillRule, Gradient, LineJoin, PathBudget, PathCommand};
use rune::{
    Color, DiagramPathSpec, El, LineCap, Path, Pixels, Shape, StrokeStyle, TextStyle, canvas, el,
};
use rune_kit::Kit;
use rune_kit_extended_tex::drawing::{Pen, Picture, Segment, Transform};

use crate::model::typeset::{Mark, Raster, Sheet};

/// The thinnest line, in points of the screen.
const THINNEST: f32 = 0.5;
/// Letters such as "m" in fonts with fine serifs have more curves than Rune draws exactly by itself;
/// beyond that it fills triangles, which look bolder at the size of print.
const LETTER: PathBudget = PathBudget::DEFAULT
    .with_max_curves_per_band(96)
    .with_max_total_curves(1_024);
/// How many pages with their sizes are kept.
const KEPT: usize = 12;

/// A part of a page: drawings, or a picture between them.
#[derive(Clone)]
enum Layer {
    Drawn(Shape),
    Picture(usize),
    Exact(usize, Rc<RefCell<Option<Exact>>>),
}

/// A part of a page as pixels.
struct Exact {
    /// The pictures that were there when it was made, by their signatures.
    made_of: Vec<Option<(u64, u64)>>,
    /// Left, top, right and bottom edge in points.
    area: [f64; 4],
    pixels: Pixels,
}

struct Kept {
    sheet: Sheet,
    scale: u32,
    layers: Rc<[Layer]>,
}

thread_local! {
    static PAGES: RefCell<Vec<Kept>> = const { RefCell::new(Vec::new()) };
}

fn color([r, g, b, a]: [f32; 4]) -> Color {
    let [r, g, b] = [r, g, b].map(|v| rune::color::srgb_decode(v.clamp(0.0, 1.0)));
    Color { r, g, b, a }
}

#[expect(clippy::cast_possible_truncation, reason = "places on a screen")]
fn place(p: [f64; 2], scale: f64) -> [f32; 2] {
    p.map(|v| (v * scale) as f32)
}

fn curves(path: &[Segment], to: impl Fn([f64; 2]) -> [f32; 2]) -> DiagramPathSpec {
    let commands = path.iter().map(|s| match s {
        Segment::Move(p) => PathCommand::MoveTo(to(*p)),
        Segment::Line(p) => PathCommand::LineTo(to(*p)),
        Segment::Curve(a, b, c) => PathCommand::CubicTo(to(*a), to(*b), to(*c)),
        Segment::Close => PathCommand::Close,
    });
    DiagramPathSpec::new(commands.collect())
}

fn outline(path: &[Segment], scale: f64) -> Path {
    path.iter().fold(Path::new(), |path, s| match s {
        Segment::Move(p) => path.move_to(place(*p, scale)),
        Segment::Line(p) => path.line_to(place(*p, scale)),
        Segment::Curve(a, b, c) => {
            path.cubic_to(place(*a, scale), place(*b, scale), place(*c, scale))
        }
        Segment::Close => path.close(),
    })
}

fn rule(even_odd: bool) -> FillRule {
    if even_odd {
        FillRule::EvenOdd
    } else {
        FillRule::NonZero
    }
}

#[expect(clippy::cast_possible_truncation, reason = "lengths on a screen")]
fn style(pen: &Pen, scale: f64) -> StrokeStyle {
    let style = StrokeStyle::new()
        .with_cap(match pen.cap {
            1 => LineCap::Round,
            2 => LineCap::Square,
            _ => LineCap::Butt,
        })
        .with_join(match pen.join {
            1 => LineJoin::Round,
            2 => LineJoin::Bevel,
            _ => LineJoin::Miter,
        })
        .with_miter_limit(pen.miter as f32);
    if pen.dashes.is_empty() {
        return style;
    }
    let dashes: Vec<f32> = pen.dashes.iter().map(|d| (d * scale) as f32).collect();
    style
        .with_dash_array(dashes)
        .with_dash_offset((pen.offset * scale) as f32)
}

fn layers(sheet: &Sheet, scale: f64) -> Rc<[Layer]> {
    let mut letters: HashMap<((usize, u16), [u64; 4]), DiagramPathSpec> = HashMap::new();
    let mut out = Vec::new();
    let mut shape = Shape::new();
    for (i, mark) in sheet.marks.iter().enumerate() {
        shape = match mark {
            Mark::Letter {
                outline,
                key,
                shape: [a, b, c, d],
                at,
                color: ink,
            } => {
                let spec = letters
                    .entry((*key, [a, b, c, d].map(|v| v.to_bits())))
                    .or_insert_with(|| {
                        let at = Transform([*a, *b, *c, *d, 0.0, 0.0]);
                        curves(outline, |p| place(at.apply(p), scale))
                    });
                let at = place(*at, scale);
                shape.fill_diagram_path_at(spec.clone(), at, color(*ink), LETTER)
            }
            Mark::Area {
                path,
                even_odd,
                color: ink,
            } => {
                let spec = curves(path, |p| place(p, scale)).with_fill_rule(rule(*even_odd));
                shape.fill_diagram_path(spec, color(*ink))
            }
            Mark::Blend {
                path,
                even_odd,
                from,
                to,
                stops,
            } => {
                let stops: Vec<(f32, Color)> = stops.iter().map(|(t, c)| (*t, color(*c))).collect();
                let blend = Gradient::linear(place(*from, scale), place(*to, scale), stops);
                shape.fill_path_gradient_with(&outline(path, scale), rule(*even_odd), blend)
            }
            Mark::Line {
                path,
                pen,
                color: ink,
            } => {
                #[expect(clippy::cast_possible_truncation, reason = "a width on a screen")]
                let width = ((pen.width * scale) as f32).max(THINNEST);
                shape.stroke_path_styled(
                    &outline(path, scale),
                    width,
                    &style(pen, scale),
                    color(*ink),
                )
            }
            Mark::Picture { .. } => {
                out.push(Layer::Drawn(shape));
                out.push(Layer::Picture(i));
                Shape::new()
            }
            Mark::Exact(_) => {
                out.push(Layer::Drawn(shape));
                out.push(Layer::Exact(i, Rc::default()));
                Shape::new()
            }
        };
    }
    out.push(Layer::Drawn(shape));
    out.into()
}

/// The layers of a page of this size, made anew only if they were not used lately.
fn kept_layers(sheet: &Sheet, scale: f32) -> Rc<[Layer]> {
    PAGES.with_borrow_mut(|pages| {
        let found = pages
            .iter()
            .position(|k| k.scale == scale.to_bits() && k.sheet.same(sheet));
        let kept = match found {
            Some(i) => pages.remove(i),
            None => Kept {
                sheet: sheet.clone(),
                scale: scale.to_bits(),
                layers: layers(sheet, f64::from(scale)),
            },
        };
        let layers = Rc::clone(&kept.layers);
        pages.push(kept);
        if pages.len() > KEPT {
            pages.remove(0);
        }
        layers
    })
}

/// A picture: the square from 0 to 1 with `y` upwards, brought to its place.
#[expect(clippy::cast_possible_truncation, reason = "places on a screen")]
fn picture(
    pixels: &Pixels,
    name: &str,
    at: &Transform,
    alpha: f32,
    cut: Option<[f64; 4]>,
    scale: f64,
) -> El {
    let [a, b, c, d, x, y] = at.0;
    let [cl, ct, cr, cb] = cut.unwrap_or([-1e5, -1e5, 1e5, 1e5]);
    let shown = el().role("image").label(name.to_owned()).opacity(alpha);
    let (shown, left, top) = if b.abs() < 1e-6 && c.abs() < 1e-6 && a > 0.0 && d < 0.0 {
        let size = [a * scale, -d * scale].map(|v| v as f32);
        let shown = shown.size(size[0], size[1]);
        (
            shown.pixels_fit(pixels, rune::SurfaceFit::Stretch),
            x,
            y + d,
        )
    } else {
        // The element is the square with `y` downwards and as large as the picture is on average.
        let side = at.scale() * scale;
        let to = [a, b, -c, -d].map(|v| (v * scale / side.max(1e-9)) as f32);
        let shown = shown
            .size(side as f32, side as f32)
            .pixels_fit(pixels, rune::SurfaceFit::Stretch)
            .origin(0.0, 0.0)
            .transform_matrix([to[0], to[1], to[2], to[3], 0.0, 0.0]);
        (shown, x + c, y + d)
    };
    let cut_at = [cl.max(-1e5), ct.max(-1e5)];
    let size = [cr - cut_at[0], cb - cut_at[1]].map(|v| (v.max(0.0) * scale) as f32);
    if cut.is_none() {
        let [left, top] = place([left, top], scale);
        return shown.absolute(left, top);
    }
    let [left, top] = place([left - cut_at[0], top - cut_at[1]], scale);
    let [cut_left, cut_top] = place(cut_at, scale);
    el().absolute(cut_left, cut_top)
        .size(size[0], size[1])
        .clip_soft(0.0)
        .child(shown.absolute(left, top))
}

/// A part of a page as pixels, twice as fine as the screen counts, which is enough for most.
fn exact(
    part: &crate::model::typeset::Exact,
    kept: &mut Option<Exact>,
    scale: f32,
    pixels: &dyn Fn(&Arc<[u8]>) -> Option<Pixels>,
) -> El {
    const FINE: f64 = 2.0;
    let signature = |p: &Pixels| p.signature();
    let pictures = part.pictures();
    let made_of: Vec<_> = pictures
        .map(|p| pixels(&p.content).as_ref().map(signature))
        .collect();
    if kept.as_ref().is_none_or(|k| k.made_of != made_of) {
        let read = |picture: &Picture| {
            let (width, height, pixels) = pixels(&picture.content)?.to_rgba()?;
            Some(Raster {
                width,
                height,
                pixels,
            })
        };
        let (area, [w, h], bytes) = part.render(f64::from(scale) * FINE, &read);
        *kept = Some(Exact {
            made_of,
            area,
            pixels: Pixels::from_rgba(w, h, bytes),
        });
    }
    let Some(kept) = kept else { return el() };
    let [l, t, r, b] = kept.area;
    let [left, top] = place([l, t], f64::from(scale));
    let [wide, high] = place([r - l, b - t], f64::from(scale));
    el().absolute(left, top)
        .size(wide, high)
        .pixels_fit(&kept.pixels, rune::SurfaceFit::Stretch)
        .a11y_hidden()
}

/// What a page shows, without its text. `pixels` reads a picture file.
pub(crate) fn sheet_drawing(
    sheet: &Sheet,
    scale: f32,
    pixels: &dyn Fn(&Arc<[u8]>) -> Option<Pixels>,
) -> Vec<El> {
    let layers = kept_layers(sheet, scale);
    #[expect(clippy::cast_possible_truncation, reason = "sizes on a screen")]
    let size = [sheet.width(), sheet.height()].map(|v| v as f32 * scale);
    let layer = |layer: &Layer| match layer {
        Layer::Drawn(shape) => Some(
            canvas(shape.clone())
                .absolute(0.0, 0.0)
                .size(size[0], size[1])
                .a11y_hidden(),
        ),
        Layer::Picture(i) => match sheet.marks.get(*i)? {
            Mark::Picture {
                content,
                name,
                at,
                alpha,
                cut,
            } => {
                let pixels = pixels(content)?;
                Some(picture(&pixels, name, at, *alpha, *cut, f64::from(scale)))
            }
            _ => None,
        },
        Layer::Exact(i, kept) => match sheet.marks.get(*i)? {
            Mark::Exact(part) => Some(exact(part, &mut kept.borrow_mut(), scale, pixels)),
            _ => None,
        },
    };
    layers.iter().filter_map(layer).collect()
}

/// The text of a page over its letters: not to be seen, but to be selected, copied and read out.
pub(crate) fn sheet_words(sheet: &Sheet, scale: f32, kit: &Kit) -> Vec<El> {
    /// How strongly selected text is marked, so that the letters below stay readable.
    const MARKED: f32 = 0.35;
    /// The size at which the width of a text is measured.
    const SIZE: f32 = 100.0;
    let lines = sheet.lines().iter().enumerate();
    lines
        .map(|(i, line)| {
            #[expect(clippy::cast_possible_truncation, reason = "places on a screen")]
            let [l, t, r, b] = line.area.map(|v| v as f32 * scale);
            let style = TextStyle::new(SIZE, 400.0);
            let wide = rune::text::measure(&line.text, &[], style, None).0.max(1.0);
            // As wide as the letters below it, so that a marked word covers the one that is seen.
            let size = (SIZE * (r - l) / wide).clamp(0.5, 2.0 * (b - t).max(1.0));
            rune::text(line.text.clone())
                .key(format!("line/{i}"))
                .font(TextStyle {
                    size,
                    line_height: b - t,
                    ..style
                })
                .color(Color::TRANSPARENT)
                .selectable(true)
                .selection_color(kit.selection().alpha(MARKED))
                .absolute(l, t)
                .h(b - t)
        })
        .collect()
}
