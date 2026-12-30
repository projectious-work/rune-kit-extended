//! How a name fits into the round shape of a concept.

/// The most characters of a name that a concept shows; the whole name stays with its part.
const MOST_SHOWN: usize = 60;
/// The most pieces of a name that a line is tried to begin with.
const MOST_PIECES: usize = 12;
/// A place where a word may be broken.
const SOFT: char = '\u{AD}';
/// Between the text and the edge.
const INSET: f64 = 6.0;

/// A name in lines and the radius that they need.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Fitted {
    pub(super) lines: Vec<String>,
    pub(super) radius: f64,
}

/// Breaks a name so that the circle around it gets as small as possible, but not smaller than
/// `least`: between words, after a hyphen, and at soft hyphens (U+00AD). `measure` gives the width
/// of a line, and `height` is that of one line.
pub(super) fn fitted(name: &str, least: f64, height: f64, measure: impl Fn(&str) -> f64) -> Fitted {
    let name = shown(name);
    let pieces = pieces(&name);
    let run = |from: usize, to: usize| measure(&line(&pieces[from..to]));
    let mut best: Option<(f64, Vec<[usize; 2]>)> = None;
    for from in 0..pieces.len().min(MOST_PIECES) {
        for to in from + 1..=pieces.len() {
            let lines = broken(pieces.len(), run(from, to) + 0.01, &run);
            let radius = around(&lines, height, &run);
            // Fewer lines are easier to read, if they cost no more room.
            let better = best.as_ref().is_none_or(|(r, l)| {
                let (new, old) = (radius.max(least), r.max(least));
                new < old - 0.01 || new < old + 0.01 && lines.len() < l.len()
            });
            if better {
                best = Some((radius, lines));
            }
        }
    }
    let (radius, lines) = best.unwrap_or_default();
    Fitted {
        lines: lines.iter().map(|&[a, b]| line(&pieces[a..b])).collect(),
        radius: radius.max(least),
    }
}

/// The parts of a name that stay whole, each with the mark that ends it: a space, a hyphen or a soft
/// hyphen.
fn pieces(name: &str) -> Vec<&str> {
    let ends = |c: char| c.is_whitespace() || c == '-' || c == SOFT;
    let pieces = name.trim().split_inclusive(ends);
    pieces.filter(|piece| !piece.trim().is_empty()).collect()
}

/// The text of a line: a soft hyphen shows only at its end.
fn line(pieces: &[&str]) -> String {
    let mut line = pieces.concat().trim_end().to_owned();
    if line.ends_with(SOFT) {
        line.push('-');
    }
    line.retain(|c| c != SOFT);
    line
}

/// A name in one line, without the places where it may be broken.
pub(super) fn whole(name: &str) -> String {
    name.replace(SOFT, "")
}

fn shown(name: &str) -> String {
    if name.chars().count() <= MOST_SHOWN {
        return name.to_owned();
    }
    let kept: String = name.chars().take(MOST_SHOWN - 1).collect();
    format!("{}\u{2026}", kept.trim_end())
}

/// The pieces of each line if no line but one with a single piece is wider than `most`.
fn broken(count: usize, most: f64, run: &impl Fn(usize, usize) -> f64) -> Vec<[usize; 2]> {
    let (mut lines, mut from) = (Vec::new(), 0);
    for to in 1..=count {
        if to == count || run(from, to + 1) > most {
            lines.push([from, to]);
            from = to;
        }
    }
    lines
}

/// The radius of the circle around the lines, one below the other with the same middle.
fn around(lines: &[[usize; 2]], height: f64, run: &impl Fn(usize, usize) -> f64) -> f64 {
    let top = lines.len() as f64 * height / 2.0;
    let far = lines
        .iter()
        .enumerate()
        .map(|(i, &[a, b])| {
            let upper = i as f64 * height - top;
            // Letters do not fill the whole height of a line.
            let edge = (upper.abs().max((upper + height).abs()) - height * 0.2).max(0.0);
            (run(a, b) / 2.0).hypot(edge)
        })
        .fold(0.0, f64::max);
    far + INSET
}
