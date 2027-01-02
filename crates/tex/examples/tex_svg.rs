//! Runs a TeX file and writes each page as an SVG picture beside it:
//! `cargo run -p rune-kit-extended-tex --example tex_svg a.tex`.
#![allow(clippy::disallowed_methods)] // A program around the engine reads and writes the files.

mod folder;

use rune_kit_extended_tex::drawing::{
    Drawing, Figure, Item, Mixing, Page, Paint, Segment, transformed,
};
use std::fmt::Write;
use std::path::PathBuf;

fn path_text(path: &[Segment]) -> String {
    let mut out = String::new();
    for s in path {
        let _ = match s {
            Segment::Move(p) => write!(out, "M{:.3} {:.3}", p[0], p[1]),
            Segment::Line(p) => write!(out, "L{:.3} {:.3}", p[0], p[1]),
            Segment::Curve(a, b, c) => write!(
                out,
                "C{:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
                a[0], a[1], b[0], b[1], c[0], c[1]
            ),
            Segment::Close => write!(out, "Z"),
        };
    }
    out
}

fn color(c: &[f32; 3]) -> String {
    let [r, g, b] = c.map(|n| (n * 255.0).round());
    format!("rgb({r},{g},{b})")
}

fn page_text(page: &Page, drawing: &Drawing) -> String {
    let (w, h) = (page.width, page.height);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}pt\" height=\"{h}pt\" viewBox=\"0 0 {w} {h}\">\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"white\"/>\n"
    );
    for (i, clip) in page.clips.iter().enumerate() {
        let within = clip
            .within
            .map_or(String::new(), |w| format!(" clip-path=\"url(#c{w})\""));
        let rule = if clip.even_odd { "evenodd" } else { "nonzero" };
        let _ = writeln!(
            out,
            "<clipPath id=\"c{i}\"{within}><path clip-rule=\"{rule}\" d=\"{}\"/></clipPath>",
            path_text(&clip.path)
        );
    }
    for (i, mask) in page.masks.iter().enumerate() {
        let kind = if mask.by_light { "luminance" } else { "alpha" };
        let _ = writeln!(
            out,
            "<mask id=\"m{i}\" style=\"mask-type:{kind}\" maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" \
             width=\"{w}\" height=\"{h}\">"
        );
        items_text(&mut out, page, &mask.items, &format!("m{i}-"), drawing);
        out.push_str("</mask>\n");
    }
    items_text(&mut out, page, &page.items, "", drawing);
    for link in &page.links {
        if let Some(border) = &link.border {
            let [l, t, r, b] = link.area;
            let _ = writeln!(
                out,
                "<rect x=\"{l}\" y=\"{t}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"{}\" \
                 stroke-width=\"{}\"/>",
                r - l,
                b - t,
                color(&border.color),
                border.width
            );
        }
    }
    out.push_str("</svg>\n");
    out
}

/// How colours mix, as CSS names it.
fn mixing_text(mixing: Mixing) -> String {
    if mixing == Mixing::Normal {
        return String::new();
    }
    let name = format!("{mixing:?}");
    let word = |c: char| match c {
        'A'..='Z' => format!("-{}", c.to_ascii_lowercase()),
        _ => c.to_string(),
    };
    let name: String = name.chars().map(word).collect();
    format!(" style=\"mix-blend-mode:{}\"", &name[1..])
}

/// A file as the address of a picture.
fn data_text(content: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let kind = if content.starts_with(&[0xFF, 0xD8]) {
        "jpeg"
    } else {
        "png"
    };
    let mut out = format!("data:image/{kind};base64,");
    for part in content.chunks(3) {
        let at = |i: usize| u32::from(part.get(i).copied().unwrap_or(0));
        let n = at(0) << 16 | at(1) << 8 | at(2);
        for i in 0..4 {
            let sign = SIGNS[(n >> (18 - 6 * i) & 63) as usize];
            out.push(if i <= part.len() {
                char::from(sign)
            } else {
                '='
            });
        }
    }
    out
}

/// The groups to which an item belongs, the outermost first.
fn groups_of(page: &Page, item: &Item) -> Vec<usize> {
    let mut out: Vec<usize> =
        std::iter::successors(item.group, |g| page.groups[*g].within).collect();
    out.reverse();
    out
}

/// Writes what a paint needs, and gives the word for it.
fn paint_text(out: &mut String, paint: &Paint, i: &str) -> String {
    match paint {
        Paint::Color(c) => color(c),
        Paint::Shading(s) => {
            let m = s.at.0.map(|n| n.to_string()).join(",");
            let place = match s.circles {
                None => format!(
                    "linearGradient id=\"s{i}\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"",
                    s.from[0], s.from[1], s.to[0], s.to[1]
                ),
                Some([a, b]) => format!(
                    "radialGradient id=\"s{i}\" fx=\"{}\" fy=\"{}\" fr=\"{a}\" cx=\"{}\" cy=\"{}\" r=\"{b}\"",
                    s.from[0], s.from[1], s.to[0], s.to[1]
                ),
            };
            let _ = write!(
                out,
                "<{place} gradientUnits=\"userSpaceOnUse\" gradientTransform=\"matrix({m})\">"
            );
            for (t, c) in &s.stops {
                let _ = write!(out, "<stop offset=\"{t}\" stop-color=\"{}\"/>", color(c));
            }
            let kind = if s.circles.is_some() {
                "radial"
            } else {
                "linear"
            };
            let _ = writeln!(out, "</{kind}Gradient>");
            format!("url(#s{i})")
        }
    }
}

/// Writes items; `group` tells the names of their shadings from those of others.
fn items_text(out: &mut String, page: &Page, items: &[Item], group: &str, drawing: &Drawing) {
    let mut open: Vec<usize> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let groups = groups_of(page, item);
        let same = open.iter().zip(&groups).take_while(|(a, b)| a == b).count();
        for _ in open.drain(same..) {
            out.push_str("</g>\n");
        }
        for g in &groups[same..] {
            let group = &page.groups[*g];
            let mask = group.mask;
            let mask = mask.map_or(String::new(), |m| format!(" mask=\"url(#m{m})\""));
            let mixing = mixing_text(group.mixing);
            let _ = writeln!(out, "<g opacity=\"{}\"{mask}{mixing}>", group.alpha);
            open.push(*g);
        }
        let i = format!("{group}{i}");
        let paint = paint_text(out, &item.paint, &i);
        let clip = item
            .clip
            .map_or(String::new(), |c| format!(" clip-path=\"url(#c{c})\""));
        let mask = item
            .mask
            .map_or(String::new(), |m| format!(" mask=\"url(#m{m})\""));
        let mixing = mixing_text(item.mixing);
        let clip = clip + &mask + &mixing;
        let alpha = if item.alpha < 1.0 {
            format!(" opacity=\"{}\"", item.alpha)
        } else {
            String::new()
        };
        let _ = match &item.shape {
            Figure::Letter { font, code, at } => {
                let glyph = &drawing.fonts[*font].glyphs[code];
                let path = path_text(&transformed(&glyph.outline, at));
                writeln!(out, "<path fill=\"{paint}\"{clip}{alpha} d=\"{path}\"/>")
            }
            Figure::Fill { path, even_odd } => {
                let rule = if *even_odd { "evenodd" } else { "nonzero" };
                let path = path_text(path);
                writeln!(
                    out,
                    "<path fill=\"{paint}\" fill-rule=\"{rule}\"{clip}{alpha} d=\"{path}\"/>"
                )
            }
            Figure::Stroke { path, pen } => {
                let dashes: Vec<String> = pen.dashes.iter().map(f64::to_string).collect();
                writeln!(
                    out,
                    "<path fill=\"none\" stroke=\"{paint}\" stroke-width=\"{}\" stroke-linecap=\"{}\" \
                     stroke-linejoin=\"{}\" stroke-miterlimit=\"{}\" stroke-dasharray=\"{}\" \
                     stroke-dashoffset=\"{}\"{clip}{alpha} d=\"{}\"/>",
                    pen.width.max(0.1),
                    ["butt", "round", "square"][usize::from(pen.cap)],
                    ["miter", "round", "bevel"][usize::from(pen.join)],
                    pen.miter,
                    dashes.join(" "),
                    pen.offset,
                    path_text(path)
                )
            }
            Figure::Picture { picture, at } => {
                let m = at.0.map(|n| n.to_string()).join(",");
                let name = data_text(&drawing.pictures[*picture].content);
                writeln!(
                    out,
                    "<image href=\"{name}\" width=\"1\" height=\"1\" preserveAspectRatio=\"none\" \
                     transform=\"matrix({m}) translate(0 1) scale(1 -1)\"{clip}{alpha}/>"
                )
            }
        };
    }
    for _ in open {
        out.push_str("</g>\n");
    }
}

fn main() -> std::io::Result<()> {
    let file = PathBuf::from(std::env::args().nth(1).unwrap_or_default());
    let outcome = folder::run_file(&file)?;
    for (i, page) in outcome.drawing.pages.iter().enumerate() {
        let name = file.with_extension(format!("{}.svg", i + 1));
        std::fs::write(name, page_text(page, &outcome.drawing))?;
    }
    println!("{}", outcome.errors.join("\n"));
    println!(
        "{} pages; not there: {:?}",
        outcome.drawing.pages.len(),
        outcome.missing
    );
    println!("{}", outcome.stop);
    Ok(())
}
