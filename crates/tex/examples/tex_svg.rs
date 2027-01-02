//! Runs a TeX file and writes each page as an SVG picture beside it:
//! `cargo run -p rune-kit-extended-tex --example tex_svg a.tex`.
#![allow(clippy::disallowed_methods)] // A program around the engine reads and writes the files.

mod folder;

use rune_kit_extended_tex::drawing::{Drawing, Page, Paint, Segment, Shape, transformed};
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
    for (i, item) in page.items.iter().enumerate() {
        let paint = match &item.paint {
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
        };
        let clip = item
            .clip
            .map_or(String::new(), |c| format!(" clip-path=\"url(#c{c})\""));
        let alpha = if item.alpha < 1.0 {
            format!(" opacity=\"{}\"", item.alpha)
        } else {
            String::new()
        };
        let _ = match &item.shape {
            Shape::Letter { font, code, at } => {
                let glyph = &drawing.fonts[*font].glyphs[code];
                let path = path_text(&transformed(&glyph.outline, at));
                writeln!(out, "<path fill=\"{paint}\"{clip}{alpha} d=\"{path}\"/>")
            }
            Shape::Fill { path, even_odd } => {
                let rule = if *even_odd { "evenodd" } else { "nonzero" };
                let path = path_text(path);
                writeln!(
                    out,
                    "<path fill=\"{paint}\" fill-rule=\"{rule}\"{clip}{alpha} d=\"{path}\"/>"
                )
            }
            Shape::Stroke { path, pen } => {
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
            Shape::Picture { picture, at } => {
                let m = at.0.map(|n| n.to_string()).join(",");
                let name = &drawing.pictures[*picture].name;
                writeln!(
                    out,
                    "<image href=\"{name}\" width=\"1\" height=\"1\" preserveAspectRatio=\"none\" \
                     transform=\"matrix({m}) translate(0 1) scale(1 -1)\"{clip}{alpha}/>"
                )
            }
        };
    }
    out.push_str("</svg>\n");
    out
}

fn main() -> std::io::Result<()> {
    let file = PathBuf::from(std::env::args().nth(1).unwrap_or_default());
    let outcome = folder::run_file(&file, std::env::args().nth(2).is_some())?;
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
