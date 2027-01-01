//! The texts of nodes: from TeX to lines of plain text with formulas between dollar signs.

use super::bit::{self, Bit, letters, next};
use super::run::Machine;
use super::{Fault, Type};

/// The most lines of one node.
const MOST_LINES: usize = 60;
const COMMAND: &str = "This command is not known here and was left out.";

/// A line of a node.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Words {
    pub(super) text: String,
    /// Whether it has formulas; a dollar sign of a plain text is `\$` then.
    pub(super) formula: bool,
}

/// How letters look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Font {
    size: i8,
    bold: bool,
    code: bool,
}

impl Font {
    /// Takes a command that changes the letters.
    pub(super) fn takes(&mut self, name: &str) -> bool {
        match name {
            "tiny" | "scriptsize" | "footnotesize" | "small" => self.size = -1,
            "normalsize" => self.size = 0,
            "large" | "Large" | "LARGE" | "huge" | "Huge" => self.size = 1,
            "bfseries" | "bf" | "textbf" | "boldmath" => self.bold = true,
            "mdseries" | "normalfont" => self.bold = false,
            "ttfamily" | "tt" | "texttt" => self.code = true,
            "rmfamily" | "sffamily" | "rm" | "sf" | "textrm" | "textsf" | "itshape" | "it"
            | "textit" | "emph" | "slshape" | "textsl" | "scshape" | "textsc" | "upshape"
            | "text" | "mbox" | "textnormal" | "selectfont" | "centering" | "strut" | "em" => {}
            _ => return false,
        }
        true
    }

    /// Smaller than the letters around it, as a small scale makes them.
    pub(super) fn shrink(&mut self) {
        self.size = -1;
    }

    /// Larger than the letters around it.
    pub(super) fn grow(&mut self) {
        self.size = 1;
    }

    pub(super) fn style(self) -> Type {
        match self {
            Font { code: true, .. } => Type::Code,
            Font { size: -1, .. } => Type::Small,
            Font { bold: true, .. } | Font { size: 1, .. } => Type::Strong,
            _ => Type::Label,
        }
    }
}

/// A command for one sign.
fn sign(name: &str) -> Option<&'static str> {
    Some(match name {
        "ldots" | "dots" | "textellipsis" => "…",
        "textbackslash" => "\\",
        "ss" => "ß",
        "quad" | "qquad" | "enspace" | "par" | "newline" => " ",
        "TeX" => "TeX",
        "LaTeX" => "LaTeX",
        "textrightarrow" => "→",
        "textbullet" => "•",
        "textdegree" => "°",
        "euro" | "texteuro" => "€",
        "S" => "§",
        _ => return None,
    })
}

/// A letter with an accent, such as `\"a`.
fn accented(accent: char, letter: char) -> Option<char> {
    const PAIRS: [(char, &str, &str); 5] = [
        ('"', "aouAOUeiy", "äöüÄÖÜëïÿ"),
        ('\'', "aeiouAEIOUcnszyY", "áéíóúÁÉÍÓÚćńśźýÝ"),
        ('`', "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
        ('^', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        ('~', "anoANO", "ãñõÃÑÕ"),
    ];
    let (_, plain, with) = PAIRS.iter().find(|(own, ..)| *own == accent)?;
    with.chars().nth(plain.chars().position(|c| c == letter)?)
}

impl Machine<'_> {
    /// The lines of a text; `font` takes what it says about its letters.
    pub(super) fn lines(&mut self, bit: &Bit, font: &mut Font) -> Result<Vec<Words>, Fault> {
        self.work.spend(bit.text().len(), || bit.place())?;
        let text = bit.text();
        let (mut lines, mut line) = (Vec::new(), Words::default());
        let mut at = 0;
        while let Some(c) = text[at..].chars().next() {
            let begin = at;
            at += c.len_utf8();
            let rest = &text[at..];
            match c {
                '$' => {
                    let long = formula_end(rest).ok_or_else(|| {
                        let place = bit.place_of(begin..at);
                        Fault::new(place, "Nothing closes this formula.")
                    })?;
                    line.math(&rest[..long]);
                    at += long + 1;
                }
                '\\' => {
                    let name = letters(rest);
                    if name.is_empty() {
                        if rest.starts_with('\\') {
                            at += 1;
                            // A distance to the next line, which has its own here.
                            let end = text[at..].starts_with('[').then(|| bit::close(text, at));
                            at = end.flatten().map_or(at, |end| end + 1);
                            lines.push(std::mem::take(&mut line));
                        } else {
                            match line.escaped(bit, at) {
                                Ok(behind) => at = behind,
                                // Without its accent the letter still says what is meant.
                                Err(fault) if rest.starts_with(['"', '\'', '`', '^', '~']) => {
                                    self.leave_out(fault)?;
                                    at = next(text, at);
                                }
                                Err(fault) => return Err(fault),
                            }
                        }
                        continue;
                    }
                    at += name.len();
                    if let Some(sign) = sign(name) {
                        line.put(sign);
                    } else if matches!(name, "color" | "textcolor") {
                        // A text has one color here, which its node says.
                        let end = text[at..].starts_with('{').then(|| bit::close(text, at));
                        at = end.flatten().map_or(at, |end| end + 1);
                    } else if !font.takes(name) {
                        self.leave_out(Fault::new(bit.place_of(begin..at), COMMAND))?;
                    }
                    at += text[at..].len() - text[at..].trim_start().len();
                }
                '{' | '}' => {}
                '~' => line.put("\u{a0}"),
                '-' if rest.starts_with("--") => {
                    at += 2;
                    line.put("—");
                }
                '-' if rest.starts_with('-') => {
                    at += 1;
                    line.put("–");
                }
                '`' if rest.starts_with('`') => {
                    at += 1;
                    line.put("“");
                }
                '\'' if rest.starts_with('\'') => {
                    at += 1;
                    line.put("”");
                }
                _ if c.is_whitespace() => line.put(" "),
                _ => line.put(&text[begin..at]),
            }
        }
        lines.push(line);
        if lines.len() > MOST_LINES {
            return Err(Fault::new(bit.place(), "This text has too many lines."));
        }
        for line in &mut lines {
            line.text = line.text.trim().to_owned();
        }
        while lines.len() > 1 && lines.last().is_some_and(|line| line.text.is_empty()) {
            lines.pop();
        }
        Ok(lines)
    }
}

/// Where the dollar sign stands that ends a formula.
fn formula_end(text: &str) -> Option<usize> {
    let mut escaped = false;
    text.find(|c| {
        let ends = c == '$' && !escaped;
        escaped = c == '\\' && !escaped;
        ends
    })
}

impl Words {
    /// Takes the sign behind a backslash at `at` that is no letter, and gives the byte where the text goes on.
    fn escaped(&mut self, bit: &Bit, mut at: usize) -> Result<usize, Fault> {
        let text = bit.text();
        let begin = at - 1;
        let rest = &text[at..];
        let sign = rest.chars().next().unwrap_or(' ');
        at = next(text, at);
        match sign {
            '(' | '[' => {
                let end = if sign == '(' { "\\)" } else { "\\]" };
                let long = text[at..].find(end).ok_or_else(|| {
                    let place = bit.place_of(begin..at);
                    Fault::new(place, "Nothing closes this formula.")
                })?;
                self.math(&text[at..at + long]);
                at += long + 2;
            }
            ',' | ';' | ':' | '!' | '/' | '-' => {
                self.put(if matches!(sign, ',' | ';' | ':') {
                    " "
                } else {
                    ""
                });
            }
            '"' | '\'' | '`' | '^' | '~' => {
                let rest = &text[at..];
                let held = rest.strip_prefix('{').unwrap_or(rest);
                let letter = held.chars().next();
                let made = letter.and_then(|letter| accented(sign, letter));
                let made = made.ok_or_else(|| {
                    let place = bit.place_of(begin..at);
                    Fault::new(place, "This letter has no such accent here.")
                })?;
                self.put(made.encode_utf8(&mut [0; 4]));
                at = next(text, at + rest.len() - held.len());
            }
            _ => self.put(sign.encode_utf8(&mut [0; 4])),
        }
        Ok(at)
    }

    fn put(&mut self, text: &str) {
        if text == " " && (self.text.is_empty() || self.text.ends_with(' ')) {
            return;
        }
        if text == "$" && self.formula {
            self.text.push('\\');
        }
        self.text.push_str(text);
    }

    fn math(&mut self, formula: &str) {
        if formula.trim().is_empty() {
            return;
        }
        if !self.formula {
            self.formula = true;
            self.text = self.text.replace('$', "\\$");
        }
        self.text.push('$');
        self.text.push_str(formula.trim());
        self.text.push('$');
    }

    /// The same in the writing of texts with formulas.
    pub(super) fn with_formulas(&self) -> String {
        if self.formula {
            self.text.clone()
        } else {
            self.text.replace('$', "\\$")
        }
    }

    /// The words between spaces; a formula is never taken apart.
    pub(super) fn words(&self) -> Vec<Words> {
        let (mut out, mut from, mut inside, mut escaped) = (Vec::new(), 0, false, false);
        let mut add = |range: std::ops::Range<usize>| {
            let text = self.text[range].to_owned();
            if !text.is_empty() {
                let formula = self.formula;
                out.push(Words { text, formula });
            }
        };
        for (at, c) in self.text.char_indices() {
            if c == '$' && !escaped && self.formula {
                inside = !inside;
            }
            escaped = c == '\\' && !escaped;
            if c == ' ' && !inside {
                add(from..at);
                from = at + 1;
            }
        }
        add(from..self.text.len());
        out
    }
}
