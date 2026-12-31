//! Rune's vector shapes and signs as items of a drawing.

use rune::shape::{Op, PathCommand};
use rune::{Color, El, FillRule, LineCap, Shape, StrokeStyle};

use super::{Move, ink};
use crate::model::export::{End, Ink, Item, Stroke, Way, rounded};

/// The free room between the edges of an element and its content: left, top, right and bottom.
pub(super) fn insets(el: &El) -> [f32; 4] {
    let (padding, border) = (el.style.padding(), el.style.border());
    [
        padding.left.value() + border.left.value(),
        padding.top.value() + border.top.value(),
        padding.right.value() + border.right.value(),
        padding.bottom.value() + border.bottom.value(),
    ]
}

fn ring(points: &[[f32; 2]], place: Move, out: &mut Vec<Way>) {
    let mut points = points.iter().map(|p| place.point(*p));
    if let Some(first) = points.next() {
        out.push(Way::Move(first));
        out.extend(points.map(Way::Line));
        out.push(Way::Close);
    }
}

fn line(points: &[[f32; 2]], closed: bool, place: Move) -> Vec<Way> {
    let mut path = Vec::with_capacity(points.len() + 1);
    ring(points, place, &mut path);
    if !closed {
        path.pop();
    }
    path
}

/// Triangles of one color as one path. All of them turn the same way, so that no seam shows
/// between two that touch.
fn triangles(points: &[[f32; 2]], place: Move, out: &mut Vec<Way>) {
    let (parts, _) = points.as_chunks::<3>();
    for [a, b, c] in parts {
        let turn = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        let corners = if turn < 0.0 {
            [*a, *c, *b]
        } else {
            [*a, *b, *c]
        };
        ring(&corners, place, out);
    }
}

fn end(cap: LineCap) -> End {
    match cap {
        LineCap::Butt => End::Flat,
        LineCap::Round => End::Round,
        LineCap::Square => End::Square,
    }
}

/// Adds a shape of an element of this size. `false` if a part of it is no plain line or area.
pub(super) fn draw(
    shape: &Shape,
    size: [f32; 2],
    place: Move,
    share: f32,
    out: &mut Vec<Item>,
) -> bool {
    if shape.view_box.is_some_and(|b| b != size) {
        return false;
    }
    let mut whole = true;
    for op in &shape.ops {
        let even = |rule: FillRule| rule == FillRule::EvenOdd;
        let mut fill = |path: Vec<Way>, even_odd: bool, color: Color| {
            if color.a * share > 0.0 && !path.is_empty() {
                out.push(Item::Fill {
                    path,
                    even_odd,
                    ink: ink(color, share),
                    says: None,
                });
            }
        };
        match op {
            Op::Hidden => {}
            Op::Rect {
                rect,
                radius,
                color,
            } => {
                let radii = [radius * place.by; 4];
                fill(rounded(place.rect(*rect), radii), false, *color);
            }
            Op::RectCorners(op) => {
                let radii = op.radii.map(|r| r * place.by);
                fill(rounded(place.rect(op.rect), radii), false, op.color);
            }
            Op::Fill { points, color, .. } => fill(line(points, true, place), false, *color),
            Op::FillCompound {
                contours,
                rule,
                color,
                ..
            } => {
                let mut path = Vec::new();
                for contour in contours {
                    ring(contour, place, &mut path);
                }
                fill(path, even(*rule), *color);
            }
            Op::FillArea { area, color, .. } => {
                let mut path = Vec::new();
                area.for_each_contour(|contour| ring(contour, place, &mut path));
                fill(path, even(area.rule()), *color);
            }
            Op::FillDiagram {
                spec,
                offset: [x, y],
                color,
                ..
            } => {
                let place = |[px, py]: [f32; 2]| place.point([px + x, py + y]);
                let path = spec.commands().iter().map(|command| match *command {
                    PathCommand::MoveTo(a) => Way::Move(place(a)),
                    PathCommand::LineTo(a) => Way::Line(place(a)),
                    PathCommand::QuadTo(a, b) => Way::Quad(place(a), place(b)),
                    PathCommand::CubicTo(a, b, c) => Way::Cubic(place(a), place(b), place(c)),
                    PathCommand::Close => Way::Close,
                });
                fill(path.collect(), even(spec.fill_rule()), *color);
            }
            Op::Tris(op) => match op.colors.as_slice() {
                [color] => {
                    let mut path = Vec::new();
                    triangles(&op.points, place, &mut path);
                    fill(path, false, *color);
                }
                colors => {
                    for (at, corners) in op.points.as_chunks::<3>().0.iter().enumerate() {
                        let mut path = Vec::new();
                        triangles(corners, place, &mut path);
                        if let Some(color) = colors.get(at).or(colors.last()) {
                            fill(path, false, *color);
                        }
                    }
                }
            },
            _ => whole &= lines(op, place, share, out),
        }
    }
    whole
}

/// Adds the lines of a shape. `false` if this part is no plain line either.
fn lines(op: &Op, place: Move, share: f32, out: &mut Vec<Item>) -> bool {
    let (path, width, style, color) = match op {
        Op::Stroke {
            points,
            closed,
            width,
            cap,
            color,
        } => {
            let path = line(points, *closed, place);
            (path, *width, (end(*cap), vec![]), *color)
        }
        Op::Segment {
            a,
            b,
            width,
            cap,
            color,
        } => {
            let path = line(&[*a, *b], false, place);
            (path, *width, (end(*cap), vec![]), *color)
        }
        Op::StrokeStyled(op) => {
            let path = line(&op.points, op.closed, place);
            let dashes = op.style.dash_array().iter().map(|d| d * place.by);
            let style = (end(op.style.cap()), dashes.collect());
            (path, op.width, style, op.color)
        }
        _ => return false,
    };
    let (end, dashes) = style;
    stroke(path, width * place.by, end, dashes, ink(color, share), out);
    true
}

fn stroke(path: Vec<Way>, width: f32, end: End, dashes: Vec<f32>, ink: Ink, out: &mut Vec<Item>) {
    if width > 0.0 && ink[3] > 0.0 && path.len() > 1 {
        out.push(Item::Stroke {
            path,
            stroke: Stroke { width, end, dashes },
            ink,
        });
    }
}

/// The value of an attribute of an SVG tag.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = tag;
    loop {
        let at = rest.find(name)?;
        let before = rest[..at].chars().next_back();
        let after = &rest[at + name.len()..];
        if before.is_none_or(char::is_whitespace)
            && let Some(value) = after.strip_prefix("=\"")
        {
            return value.split('"').next();
        }
        rest = after;
    }
}

/// The circle of a tag as a path.
fn circle(tag: &str) -> Option<String> {
    let [x, y, r] = ["cx", "cy", "r"].map(|a| attribute(tag, a)?.parse::<f32>().ok());
    let (x, y, r) = (x?, y?, r?);
    let (left, right) = (x - r, x + r);
    Some(format!(
        "M{left} {y}A{r} {r} 0 1 1 {right} {y}A{r} {r} 0 1 1 {left} {y}Z"
    ))
}

/// Adds a sign, whose lines and areas are paths, in one color over this rectangle. `false` if it
/// has something else.
pub(super) fn icon(
    body: &str,
    view: Option<[f32; 4]>,
    [x, y, w, h]: [f32; 4],
    color: Ink,
    out: &mut Vec<Item>,
) -> bool {
    let Some([left, top, wide, high]) = view else {
        return false;
    };
    let by = (w / wide).min(h / high);
    let place = Move {
        by,
        to: [
            x + (w - wide * by) / 2.0 - left * by,
            y + (h - high * by) / 2.0 - top * by,
        ],
    };
    let start = out.len();
    for tag in body.split('<').skip(1) {
        let name = tag.split([' ', '>', '/']).next().unwrap_or_default();
        if name.is_empty() || matches!(name, "svg" | "title") {
            continue;
        }
        let plain = ["opacity", "transform", "fill-opacity", "stroke-opacity"];
        let path = match name {
            "path" => attribute(tag, "d").map(str::to_owned),
            "circle" => circle(tag),
            _ => None,
        };
        let Some(d) = path.as_deref() else {
            out.truncate(start);
            return false;
        };
        if plain.iter().any(|a| attribute(tag, a).is_some()) {
            out.truncate(start);
            return false;
        }
        let mut shape = Shape::new();
        let line = attribute(tag, "stroke").is_some_and(|s| s != "none");
        // As in Rune, what has a line and names no ground has none.
        if attribute(tag, "fill").map_or(!line, |f| f != "none") {
            let even = attribute(tag, "fill-rule") == Some("evenodd");
            let rule = if even {
                FillRule::EvenOdd
            } else {
                FillRule::NonZero
            };
            shape = shape.fill_svg_with(d, rule, Color::WHITE);
        }
        if line {
            let width = attribute(tag, "stroke-width").and_then(|w| w.parse().ok());
            let cap = match attribute(tag, "stroke-linecap") {
                Some("round") => LineCap::Round,
                Some("square") => LineCap::Square,
                _ => LineCap::Butt,
            };
            let style = StrokeStyle::new().with_cap(cap);
            shape = shape.stroke_svg_styled(d, width.unwrap_or(1.0), &style, Color::WHITE);
        }
        if !draw(&shape, [wide, high], place, 1.0, out) {
            out.truncate(start);
            return false;
        }
    }
    for item in &mut out[start..] {
        if let Item::Fill { ink, .. } | Item::Stroke { ink, .. } = item {
            *ink = color;
        }
    }
    true
}
