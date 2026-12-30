//! Letters with raised and lowered parts, as in H₃O⁺, and the signs that commands stand for.

use super::ChemistryError;
use super::elements::is_element;
use super::sketch::{CAPITAL, Ink, Measure, SMALL, Word};

/// Where a piece of text stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Level {
    Line,
    Below,
    Above,
}

/// Letters of one kind.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Run {
    pub text: String,
    pub level: Level,
    pub italic: bool,
}

impl Run {
    pub(super) fn new(text: impl Into<String>, level: Level) -> Run {
        Run {
            text: text.into(),
            level,
            italic: false,
        }
    }
}

/// How far raised letters stand above the baseline, and lowered ones below, in sizes of the text.
const UP: f32 = 0.38;
const DOWN: f32 = 0.18;

/// The sign for the name of a command.
pub(super) fn sign(name: &str) -> Option<&'static str> {
    Some(match name {
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" | "varepsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" => "θ",
        "kappa" => "κ",
        "lambda" => "λ",
        "mu" => "μ",
        "nu" => "ν",
        "xi" => "ξ",
        "pi" => "π",
        "rho" => "ρ",
        "sigma" => "σ",
        "tau" => "τ",
        "phi" | "varphi" => "φ",
        "chi" => "χ",
        "psi" => "ψ",
        "omega" => "ω",
        "Gamma" => "Γ",
        "Delta" | "triangle" => "Δ",
        "Lambda" => "Λ",
        "Sigma" => "Σ",
        "Phi" => "Φ",
        "Psi" => "Ψ",
        "Omega" => "Ω",
        "bullet" => "•",
        "cdot" => "·",
        "circ" | "degree" => "°",
        "pm" => "±",
        "times" => "×",
        "approx" | "ca" => "~",
        "oplus" => "⊕",
        "ominus" => "⊖",
        "ldots" | "dots" => "…",
        "infty" => "∞",
        "%" => "%",
        "&" => "&",
        "#" => "#",
        "$" => "$",
        "_" => "_",
        "{" => "{",
        "}" => "}",
        "," | ";" | ":" | " " | "quad" => "\u{2009}",
        "!" => "",
        _ => return None,
    })
}

/// The name of the command at `from`, behind its backslash, and where it ends.
pub(super) fn command(letters: &[char], from: usize) -> (String, usize) {
    let mut to = from;
    while letters.get(to).is_some_and(char::is_ascii_alphabetic) {
        to += 1;
    }
    if to == from && from < letters.len() {
        return (letters[from].to_string(), from + 1);
    }
    let name = letters[from..to].iter().collect();
    // The blank behind a command only ends its name.
    if letters.get(to) == Some(&' ') {
        to += 1;
    }
    (name, to)
}

/// The end of a group whose bracket opens at `from`: the place of its partner.
pub(super) fn partner(letters: &[char], from: usize) -> Result<usize, ChemistryError> {
    let open = letters.get(from).copied().unwrap_or('{');
    let close = match open {
        '[' => ']',
        '(' => ')',
        _ => '}',
    };
    let mut depth = 0_usize;
    let mut at = from;
    while let Some(&c) = letters.get(at) {
        if c == '\\' {
            at += 1;
        } else if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Ok(at);
            }
        }
        at += 1;
    }
    Err(ChemistryError::Bracket { index: from })
}

/// A minus sign as wide as a plus, where the text has a hyphen.
pub(super) fn minus(text: &str) -> String {
    text.replace('-', "\u{2212}")
}

/// The letters `from..to` as runs: `_` and `^` lower and raise, `$` slants, `{}` groups.
pub(super) fn runs(letters: &[char], from: usize, to: usize) -> Result<Vec<Run>, ChemistryError> {
    let mut out: Vec<Run> = Vec::new();
    let mut at = from;
    let mut italic = false;
    let mut add = |text: &str, level: Level, italic: bool| match out.last_mut() {
        Some(last) if last.level == level && last.italic == italic => last.text.push_str(text),
        _ => out.push(Run {
            text: text.into(),
            level,
            italic,
        }),
    };
    let mut level = Level::Line;
    while at < to {
        let c = letters[at];
        match c {
            '_' | '^' => {
                level = if c == '_' { Level::Below } else { Level::Above };
                at += 1;
                if at >= to || matches!(letters[at], '_' | '^') {
                    return Err(ChemistryError::Character { index: at.min(to) });
                }
                continue;
            }
            '$' => {
                italic = !italic;
                at += 1;
                continue;
            }
            '{' => {
                let end = partner(letters, at)?;
                for run in plain_runs(letters, at + 1, end.min(to))? {
                    let raised = if level == Level::Line {
                        run.level
                    } else {
                        level
                    };
                    let text = if raised == Level::Line {
                        run.text
                    } else {
                        minus(&run.text)
                    };
                    add(&text, raised, italic || run.italic);
                }
                at = end + 1;
            }
            '}' => return Err(ChemistryError::Bracket { index: at }),
            '\\' => {
                let (name, end) = command(letters, at + 1);
                if matches!(&*name, "text" | "mathrm" | "textrm" | "mathit" | "mathbf") {
                    at = end;
                    continue;
                }
                let sign = sign(&name).ok_or(ChemistryError::Unsupported { index: at })?;
                add(sign, level, false);
                at = end;
            }
            c => {
                let mut text = c.to_string();
                if level != Level::Line {
                    text = minus(&text);
                }
                add(&text, level, italic && c.is_alphabetic());
                at += 1;
            }
        }
        level = Level::Line;
    }
    Ok(out)
}

/// Runs of a group inside another one; the depth is limited by the length of the text and by the
/// groups that [`partner`] finds.
fn plain_runs(letters: &[char], from: usize, to: usize) -> Result<Vec<Run>, ChemistryError> {
    let mut depth = 0_usize;
    for c in &letters[from..to] {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth > super::MAX_DEPTH {
            return Err(ChemistryError::TooLarge { limit: "levels" });
        }
    }
    runs(letters, from, to)
}

/// The text of a written label without its marks.
#[cfg(feature = "export")]
pub(super) fn plain(pieces: &[String]) -> String {
    let all: Vec<char> = pieces.concat().chars().collect();
    let runs = runs(&all, 0, all.len()).unwrap_or_default();
    runs.into_iter().map(|r| r.text).collect()
}

/// The meaning of the letters by the element that they begin with.
pub(super) fn ink(text: &str) -> Ink {
    let mut letters = text.chars();
    let first = letters.next().filter(char::is_ascii_uppercase);
    let Some(first) = first else {
        return Ink::Text;
    };
    let mut name = first.to_string();
    if let Some(second) = letters.next().filter(char::is_ascii_lowercase) {
        name.push(second);
        if !is_element(&name) {
            name.pop();
        }
    }
    match &*name {
        "O" => Ink::Oxygen,
        "N" => Ink::Nitrogen,
        "S" | "Se" => Ink::Sulfur,
        "P" | "B" => Ink::Phosphorus,
        "F" | "Cl" | "Br" | "I" => Ink::Halogen,
        _ => Ink::Text,
    }
}

/// Sets runs beside each other from the origin; gives the words and their width.
pub(super) fn set(runs: &[Run], size: f32, ink: Ink, measure: Measure<'_>) -> (Vec<Word>, f32) {
    let mut x = 0.0;
    let mut out = Vec::with_capacity(runs.len());
    for run in runs {
        let (scale, y) = match run.level {
            Level::Line => (1.0, 0.0),
            Level::Below => (SMALL, DOWN),
            Level::Above => (SMALL, -UP),
        };
        let width = measure(&run.text, size * scale, run.italic);
        out.push(Word {
            text: run.text.clone(),
            at: [x, y * size],
            width,
            size: size * scale,
            italic: run.italic,
            ink,
        });
        x += width;
    }
    (out, x)
}

/// The box around the letters of a word, a little larger than they are: left, top, right, bottom.
pub(super) fn shadow(word: &Word, room: f32) -> [f32; 4] {
    let [x, y] = word.at;
    [
        x - room,
        y - CAPITAL * word.size - room,
        x + word.width + room,
        y + room,
    ]
}
