//! The errors and warnings in the log of LaTeX.

use super::{LATEX_LOG, LATEX_NOTES, plain};

/// How bad it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LatexNoteKind {
    /// The pages are missing or wrong.
    Error,
    /// Something is missing, such as what a reference leads to.
    Warning,
    /// A line or a page is too full or too empty.
    Layout,
}

/// Something that LaTeX said about the source.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LatexNote {
    /// How bad it is.
    pub kind: LatexNoteKind,
    /// The file, as the log names it; without one the log did not say.
    pub file: Option<String>,
    /// The line, from 1.
    pub line: Option<usize>,
    /// What is wrong, in the words of the log.
    pub words: String,
    /// The last words that LaTeX read before it stopped, as they are in the line.
    pub near: Option<String>,
}

impl LatexNote {
    /// A note, such as one that the host found itself.
    pub fn new(kind: LatexNoteKind, line: Option<usize>, words: impl Into<String>) -> LatexNote {
        LatexNote {
            kind,
            file: None,
            line,
            words: words.into(),
            near: None,
        }
    }

    /// The same in this file.
    #[must_use]
    pub fn in_file(mut self, file: impl Into<String>) -> LatexNote {
        self.file = Some(file.into());
        self
    }
}

/// TeX breaks the lines of its log after so many bytes.
const WIDTH: usize = 79;
/// The most lines that belong to one message.
const LINES: usize = 20;
/// The most bytes of a message.
const WORDS: usize = 2_000;
/// The most files that are open at once.
const DEEPEST: usize = 500;

/// The lines of a log as they were before TeX broke them.
fn whole_lines(log: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    for line in log.lines() {
        let line = line.trim_end_matches('\r');
        match out.last_mut() {
            Some(last) if open && last.len() < WORDS => last.push_str(line),
            _ => out.push(line.to_owned()),
        }
        open = line.len() == WIDTH;
    }
    out
}

/// The files that TeX is in, from the brackets in its log.
#[derive(Default)]
struct Files(Vec<Option<String>>);

impl Files {
    /// Follows the brackets of a line.
    fn follow(&mut self, line: &str) {
        let mut rest = line;
        while let Some(at) = rest.find(['(', ')']) {
            let opens = rest[at..].starts_with('(');
            rest = &rest[at + 1..];
            if !opens {
                self.0.pop();
                continue;
            }
            let quoted = rest.strip_prefix('"').and_then(|own| own.split_once('"'));
            let name = match quoted {
                Some((name, _)) => name,
                None => {
                    let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '(' | ')'));
                    &rest[..end.unwrap_or(rest.len())]
                }
            };
            let last = name.rsplit(['/', '\\']).next().unwrap_or(name);
            let named = last.contains('.') && !last.ends_with('.') && !last.starts_with('.');
            if self.0.len() < DEEPEST {
                self.0.push(named.then(|| plain(name).to_owned()));
            }
            rest = &rest[name.len()..];
        }
    }

    fn now(&self) -> Option<String> {
        self.0.iter().rev().find_map(Clone::clone)
    }
}

/// The number at the start of a text.
fn number(text: &str) -> Option<usize> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    text[..end].parse().ok()
}

/// The line that a message names.
fn line_in(words: &str) -> Option<usize> {
    ["on input line ", "at lines ", "at line "]
        .iter()
        .find_map(|lead| number(words.rsplit_once(lead)?.1))
}

/// `name.tex:12: words`, as `-file-line-error` writes it.
fn by_file(line: &str) -> Option<(&str, usize, &str)> {
    let mut from = 0;
    while let Some(at) = line[from..].find(':').map(|at| from + at) {
        let rest = &line[at + 1..];
        if let Some(number) = number(rest) {
            let digits = rest.find(':')?;
            let all = rest[..digits].bytes().all(|b| b.is_ascii_digit());
            let named = line[..at].contains('.') && !line[..at].contains(['(', ')']);
            return (all && named).then(|| (&line[..at], number, rest[digits + 1..].trim()));
        }
        from = at + 1;
    }
    None
}

/// The last command or word of a text.
fn last_word(text: &str) -> Option<String> {
    let text = text.trim_end();
    let word = text.rsplit(char::is_whitespace).next()?;
    let word = word.rfind('\\').map_or(word, |at| &word[at..]);
    (!word.is_empty() && word != "...").then(|| word.to_owned())
}

/// A warning, and how its further lines begin.
fn warning(line: &str) -> Option<(LatexNoteKind, String)> {
    let (who, _) = line.split_once("Warning: ")?;
    let who = who.trim();
    let own = match who.split_once(' ') {
        None if who == "LaTeX" || who == "pdfTeX" => "",
        Some(("LaTeX", "Font")) => "Font",
        Some(("Package" | "Class" | "Library", name)) => name,
        _ => return None,
    };
    Some((LatexNoteKind::Warning, format!("({own})")))
}

/// Reads the errors and warnings of a log, in its order. What the log says more than once is one note.
/// Of a log above [`LATEX_LOG`] the end is read, and of more than [`LATEX_NOTES`] the errors stay first.
///
/// A log in another form gives no notes; it never fails.
pub fn read_latex_log(log: &str) -> Vec<LatexNote> {
    let from = log.ceil_char_boundary(log.len().saturating_sub(LATEX_LOG));
    let lines = whole_lines(&log[from..]);
    let (mut files, mut out) = (Files::default(), Vec::<LatexNote>::new());
    let mut seen = std::collections::HashSet::new();
    let mut at = 0;
    while let Some(line) = lines.get(at) {
        at += 1;
        let error = line.strip_prefix("! ").map(|words| (None, None, words));
        let error = error.or_else(|| {
            let (file, line, words) = by_file(line)?;
            Some((Some(plain(file).to_owned()), Some(line), words))
        });
        let mut note = if let Some((file, line, words)) = error {
            let mut note = LatexNote::new(LatexNoteKind::Error, line, words);
            note.file = file;
            // The place stands a few lines further down.
            for next in lines[at..].iter().take(LINES) {
                if next.starts_with("! ") || by_file(next).is_some() {
                    break;
                }
                if let Some(place) = next.strip_prefix("l.")
                    && let Some(number) = number(place)
                {
                    let digits = place.find(|c: char| !c.is_ascii_digit());
                    note.line = note.line.or(Some(number));
                    note.near = digits.and_then(|end| last_word(&place[end..]));
                    break;
                }
            }
            note
        } else if let Some((kind, lead)) = warning(line) {
            let mut words = line
                .split_once("Warning: ")
                .map_or("", |own| own.1)
                .to_owned();
            for next in lines[at..].iter().take(LINES) {
                let Some(more) = next.strip_prefix(&*lead).filter(|_| lead.len() > 2) else {
                    break;
                };
                at += 1;
                words.push(' ');
                words.push_str(more.trim());
            }
            LatexNote::new(kind, line_in(&words), words.trim())
        } else if ["Overfull \\", "Underfull \\"]
            .iter()
            .any(|lead| line.starts_with(lead))
        {
            LatexNote::new(LatexNoteKind::Layout, line_in(line), line.trim())
        } else {
            files.follow(line);
            continue;
        };
        note.words.truncate(note.words.floor_char_boundary(WORDS));
        note.file = note.file.or_else(|| files.now());
        let same = (note.kind, note.file.clone(), note.line, note.words.clone());
        if seen.insert(same) {
            out.push(note);
        }
    }
    if out.len() > LATEX_NOTES {
        out.sort_by_key(|note| note.kind);
        out.truncate(LATEX_NOTES);
    }
    out
}
