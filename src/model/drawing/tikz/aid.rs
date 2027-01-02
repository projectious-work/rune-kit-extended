//! What can stand at the caret, and the help beside the text.

use std::collections::BTreeSet;
use std::ops::Range;

use super::super::parts::{Say, guide};
use super::Tikz;
use super::bit::without_comments;
use super::style::COLORS;
use crate::model::base::{SourceHint, SourceOption};

/// The most names of nodes that are offered.
const MOST_NAMES: usize = 200;

/// Each with what it means, what is written, and how far before its end the caret goes.
type Known = (&'static str, &'static str, &'static str, usize);

const COMMANDS: [Known; 9] = [
    ("\\draw", "a line", "\\draw (0,0) -- (1,1);", 1),
    (
        "\\node",
        "a text, with a name for lines",
        "\\node (a) at (0,0) {A};",
        2,
    ),
    ("\\fill", "an area", "\\fill (0,0) circle (1);", 1),
    (
        "\\filldraw",
        "an area with an outline",
        "\\filldraw (0,0) circle (1);",
        1,
    ),
    (
        "\\path",
        "a path that only its options draw",
        "\\path (0,0);",
        1,
    ),
    (
        "\\coordinate",
        "a name for a place",
        "\\coordinate (p) at (0,0);",
        1,
    ),
    (
        "\\foreach",
        "the same for several values",
        "\\foreach \\x in {1,...,5}\n  \\draw (\\x,0) circle (0.2);",
        1,
    ),
    (
        "\\begin{scope}",
        "options for several paths",
        "\\begin{scope}[]\n\\end{scope}",
        13,
    ),
    (
        "\\tikzset",
        "styles with a name",
        "\\tikzset{box/.style={draw}}",
        2,
    ),
];

const PATH: [Known; 11] = [
    ("--", "a straight line to", "-- ", 0),
    ("-|", "to the side, then up or down", "-| ", 0),
    ("|-", "up or down, then to the side", "|- ", 0),
    ("to", "a line that options can bend", "to[bend left] ", 0),
    ("edge", "a line of its own to", "edge ", 0),
    ("node", "a text on the line", "node[above] {}", 1),
    ("circle", "a circle around this place", "circle (1)", 1),
    (
        "rectangle",
        "a rectangle to this corner",
        "rectangle (1,1)",
        1,
    ),
    ("arc", "a part of a circle", "arc (0:90:1)", 1),
    ("grid", "a grid to this corner", "grid (2,2)", 1),
    ("cycle", "back to where it began", "cycle", 0),
];

const OPTIONS: [Known; 30] = [
    ("->", "an arrow", "->", 0),
    ("<->", "arrows at both ends", "<->", 0),
    ("thick", "a thick line", "thick", 0),
    ("very thick", "a very thick line", "very thick", 0),
    ("dashed", "a line of strokes", "dashed", 0),
    ("dotted", "a line of dots", "dotted", 0),
    ("draw", "with an outline", "draw", 0),
    ("fill", "filled with a color", "fill=blue!20", 0),
    (
        "rounded corners",
        "with round corners",
        "rounded corners",
        0,
    ),
    ("circle", "the shape of a node", "circle", 0),
    ("ellipse", "the shape of a node", "ellipse", 0),
    ("diamond", "the shape of a node", "diamond", 0),
    (
        "minimum size",
        "how large a node is at least",
        "minimum size=1cm",
        0,
    ),
    (
        "minimum width",
        "how wide a node is at least",
        "minimum width=2cm",
        0,
    ),
    (
        "text width",
        "how wide the lines of its text are",
        "text width=3cm",
        0,
    ),
    (
        "align",
        "where the lines of its text begin",
        "align=center",
        0,
    ),
    ("above", "above this place", "above", 0),
    ("below", "below this place", "below", 0),
    ("left", "to the left of this place", "left", 0),
    ("right", "to the right of this place", "right", 0),
    ("above=of", "above another node", "above=of ", 0),
    ("below=of", "below another node", "below=of ", 0),
    ("left=of", "to the left of another node", "left=of ", 0),
    ("right=of", "to the right of another node", "right=of ", 0),
    ("bend left", "bent to the left", "bend left", 0),
    ("bend right", "bent to the right", "bend right", 0),
    ("midway", "in the middle of the line", "midway", 0),
    ("scale", "larger or smaller", "scale=0.8", 0),
    (
        "node distance",
        "how far nodes are apart",
        "node distance=1cm",
        0,
    ),
    ("help lines", "quiet lines of a grid", "help lines", 0),
];

/// Where the caret is.
enum Place {
    /// Behind a backslash, or where a command begins.
    Command(usize),
    Option(usize),
    Color(usize),
    Name(usize),
    Path(usize),
}

/// The byte where the letters before the end begin.
fn word(text: &str, also: &[char]) -> usize {
    let rest = text.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || also.contains(&c));
    rest.len()
}

fn place(before: &str) -> Option<Place> {
    if let Some(at) = before.rfind('\\')
        && before[at + 1..].chars().all(|c| c.is_ascii_alphabetic())
    {
        return Some(Place::Command(at));
    }
    // The brackets that are open at the caret, each with whether it stands in a path and holds the text
    // of a node; and whether a path is open.
    let (mut open, mut path, mut escaped) = (Vec::new(), false, false);
    for (at, c) in before.char_indices() {
        if std::mem::take(&mut escaped) {
            path |= c.is_ascii_alphabetic();
            continue;
        }
        match c {
            '\\' => escaped = true,
            '{' => {
                open.push((at, c, path, path && is_node(&before[..at])));
                path = false;
            }
            '[' | '(' => open.push((at, c, path, false)),
            '}' | ']' | ')' => {
                if let Some((_, _, before, node)) = open.pop() {
                    // A scope, a loop or a definition is no path that goes on.
                    path = before && (node || c != '}' || !open.is_empty());
                }
            }
            ';' => path = false,
            _ => {}
        }
    }
    match open.last() {
        Some((_, _, _, true)) => None,
        Some((at, '[', ..)) => {
            let inside = &before[at + 1..];
            let begin = inside.rfind([',', '[']).map_or(0, |at| at + 1);
            let own = &inside[begin..];
            let begin = at + 1 + begin + own.len() - own.trim_start().len();
            let own = &before[begin..];
            if let Some((_, value)) = own.split_once('=') {
                if value.starts_with("of ") || value.contains(" of ") {
                    return Some(Place::Name(word(before, &['-', '_'])));
                }
                let color = ["draw=", "fill=", "color=", "text="];
                let starts = color.iter().any(|c| own.starts_with(c));
                return starts.then(|| Place::Color(word(before, &[])));
            }
            Some(Place::Option(begin))
        }
        Some((at, '(', ..)) => {
            let inside = &before[at + 1..];
            let named = inside
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
            named.then_some(Place::Name(at + 1))
        }
        _ if path => Some(Place::Path(word(before, &['-', '|']))),
        // In the body of a loop or a scope, but not in the text of a node.
        _ => before
            .trim_end()
            .ends_with([';', '}', '{', ']'])
            .then_some(Place::Command(before.len()))
            .or_else(|| {
                before
                    .trim()
                    .is_empty()
                    .then_some(Place::Command(before.len()))
            }),
    }
}

/// Whether a brace behind this text begins the text of a node.
fn is_node(before: &str) -> bool {
    let from = before.rfind(';').map_or(0, |at| at + 1);
    let own = &before[from..];
    own.contains("node") && !own.contains("\\foreach")
}

/// The names that nodes and places have in a text.
fn names(text: &str) -> BTreeSet<&str> {
    let mut out = BTreeSet::new();
    for (at, _) in text.match_indices('(') {
        let inside = &text[at + 1..];
        let end = inside.find([')', '(', '\n']).unwrap_or(0);
        let name = &inside[..end];
        let good = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ' ');
        let letter = name.starts_with(|c: char| c.is_ascii_alphabetic());
        if letter && name.chars().all(good) {
            out.insert(name);
        }
        if out.len() >= MOST_NAMES {
            break;
        }
    }
    out
}

impl Tikz {
    /// What can stand at the byte `caret`. `say` gives the details in the language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(before) = text.get(..caret) else {
            return Vec::new();
        };
        let plain = without_comments(before);
        // Within a comment nothing is offered.
        let line = before.rfind('\n').map_or(0, |at| at + 1);
        if plain[line..] != before[line..] {
            return Vec::new();
        }
        let Some(place) = place(&plain) else {
            return Vec::new();
        };
        let known = |from: usize, all: &[Known]| -> Vec<SourceOption> {
            let made = all.iter().map(|(label, means, insert, back)| {
                SourceOption::new(*label, say(means), from..caret, *insert).back(*back)
            });
            made.collect()
        };
        let plainly = |range: Range<usize>, name: &str, means: &str| {
            SourceOption::new(name, say(means), range, name)
        };
        match place {
            Place::Command(from) => known(from, &COMMANDS),
            Place::Option(from) => {
                let mut out = known(from, &OPTIONS);
                let colors = COLORS.iter();
                out.extend(colors.map(|name| plainly(from..caret, name, "a color of the theme")));
                out
            }
            Place::Color(from) => {
                let colors = COLORS.iter();
                let colors = colors.map(|name| plainly(from..caret, name, "a color of the theme"));
                colors.collect()
            }
            Place::Name(from) => {
                // The name that is being typed is none yet.
                let own = &text[from..caret];
                let mut all = names(&text[..from]);
                all.extend(names(&text[caret..]));
                let all = all.into_iter().filter(|name| *name != own);
                all.map(|name| plainly(from..caret, name, "a node or a place"))
                    .collect()
            }
            Place::Path(from) => known(from, &PATH),
        }
    }

    /// The help beside the text: each form with an example and its meaning.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        guide(
            &[
                (
                    "\\draw (0,0) -- (2,1);",
                    "a line between two places; 1 is a centimeter",
                ),
                (
                    "\\draw[->, thick, blue] (0,0) -- (2,0);",
                    "an arrow; its options stand in square brackets",
                ),
                (
                    "\\node[draw] (a) at (0,2) {Start};",
                    "a node with a name and a text",
                ),
                (
                    "\\node[draw, circle] (b) at (3,2) {$x^2$};",
                    "a round node with a formula",
                ),
                (
                    "\\draw[->] (0,2) to[bend left] node[above] {goes} (3,2);",
                    "a bent line with a text above it",
                ),
                (
                    "\\fill[red!20] (0,0) circle (0.5);",
                    "an area in a pale color",
                ),
                (
                    "\\draw (0,0) rectangle (2,1);",
                    "a rectangle between two corners",
                ),
                (
                    "\\foreach \\x in {0,1,...,4} \\draw (\\x,0) -- (\\x,1);",
                    "the same for several values",
                ),
                (
                    "\\draw plot[domain=0:4] (\\x,{sin(\\x*90)});",
                    "the curve of a function; angles are in degrees",
                ),
            ],
            say,
        )
    }
}
