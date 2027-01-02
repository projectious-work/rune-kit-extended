//! A line of a song: words with chords over the syllables where they begin.

use crate::view::tokens::Readable;
use rune::{Color, El, TextSelection, TextStyle, col, row, text};
use rune_kit::Kit;

use super::shown;
use crate::model::base::effort::Room;
use crate::model::chords::{ChordMark, GridCell, LyricPiece, Naming};
use crate::view::messages::ChordMessages;
use crate::view::render::letters_of;
use crate::view::tokens::{measures, text_roles};

/// How the lines of one song are written.
pub(super) struct Lines<'a> {
    pub(super) kit: &'a Kit,
    pub(super) room: &'a Room,
    pub(super) words: &'a ChordMessages,
    pub(super) naming: Naming,
    body: TextStyle,
    chord: TextStyle,
    code: TextStyle,
}

/// The keys of the texts of a line, by which a copy knows them: a chord over words, one before a space, words
/// that go on, the same with a hyphen that the page added, the last ones before a space, and a beat.
const CHORD: &str = "chord";
const ALONE: &str = "chord-alone";
const WORDS: &str = "words";
const JOINED: &str = "words-joined";
const LAST: &str = "words-last";
const BEAT: &str = "beat";
/// How a beat without a chord looks.
const STROKE: &str = "·";

/// What a copy of several texts of a song has: its lines as ChordPro writes them, without the pictures
/// of the fingerings. `None` for one text, which is copied as it stands there.
pub(super) fn copied(chosen: &TextSelection) -> Option<String> {
    let texts: Vec<_> = chosen.texts().iter().filter(|t| t.is_selected()).collect();
    if texts.len() < 2 {
        return None;
    }
    let mut out = String::new();
    let mut before = None;
    for piece in texts {
        let (key, path) = (piece.key().unwrap_or_default(), piece.path());
        // The pictures lie in one child of the song, whose own key may hold any word.
        let part = path.split('/').next().unwrap_or_default();
        if part.ends_with("%2Ffingerings") || key.ends_with("/steps") {
            continue;
        }
        // Up to the line: a word lies in its syllables and these in a word, a beat in a bar.
        let above = match key {
            CHORD | ALONE | WORDS | JOINED | LAST => 3,
            _ if key.starts_with(BEAT) => 2,
            _ => 0,
        };
        let line = path.rsplitn(above + 1, '/').last();
        if before.is_some_and(|before| before != line) {
            out.truncate(out.trim_end().len());
            out.push('\n');
        }
        before = Some(line);
        let words = piece.text();
        match key {
            CHORD => out.extend(["[", words, "]"]),
            ALONE => out.extend(["[", words, "] "]),
            WORDS => out.push_str(words),
            JOINED => out.push_str(words.strip_suffix('-').unwrap_or(words)),
            _ if above == 0 => out.push_str(words),
            _ if words == STROKE => out.push_str(". "),
            _ => out.extend([words, " "]),
        }
    }
    out.truncate(out.trim_end().len());
    (!out.is_empty()).then_some(out)
}

/// Words without a space between them, and what stands over them.
struct Chunk {
    over: Option<String>,
    words: String,
}

impl<'a> Lines<'a> {
    pub(super) fn new(
        kit: &'a Kit,
        room: &'a Room,
        words: &'a ChordMessages,
        naming: Naming,
    ) -> Lines<'a> {
        let roles = text_roles(kit);
        let body = roles.style(roles.body);
        Lines {
            kit,
            room,
            words,
            naming,
            body,
            chord: TextStyle {
                weight: 600.0,
                ..body
            },
            code: roles.style(roles.code),
        }
    }

    fn mark(&self, mark: &ChordMark) -> String {
        match mark {
            ChordMark::Chord(chord) => chord.name(self.naming),
            ChordMark::Words(words) => shown(words, self.room),
        }
    }

    /// What a voice says for a line: each chord before the words over which it stands.
    pub(super) fn said(&self, pieces: &[LyricPiece]) -> String {
        let mut said: Vec<String> = Vec::new();
        for piece in pieces {
            let over = piece.over.as_ref().map(|mark| match mark {
                ChordMark::Chord(chord) => self.words.say(chord, self.naming),
                ChordMark::Words(words) => words.clone(),
            });
            let words = piece.words.trim();
            match over {
                Some(over) if words.is_empty() => said.push(over),
                Some(over) => said.push(format!("{over}: {words}")),
                None if words.is_empty() => {}
                None => said.push(words.to_owned()),
            }
        }
        said.join(", ")
    }

    /// The words of a line, each with its chunks. A line may break between two words, not within one.
    fn units(&self, pieces: &[LyricPiece]) -> Vec<(Vec<Chunk>, bool)> {
        let mut units: Vec<(Vec<Chunk>, bool)> = Vec::new();
        for piece in pieces {
            let mut over = piece.over.as_ref().map(|mark| self.mark(mark));
            let mut parts: Vec<&str> = piece.words.split_inclusive(char::is_whitespace).collect();
            if parts.is_empty() {
                parts.push("");
            }
            for part in parts {
                let words = part.trim();
                let ends = words.len() < part.len();
                if words.is_empty() && over.is_none() {
                    // Several spaces in a row, or one before the first word.
                    if let Some((_, ended)) = units.last_mut() {
                        *ended = true;
                    }
                    continue;
                }
                let words = shown(words, self.room);
                let chunk = Chunk {
                    over: over.take(),
                    words,
                };
                match units.last_mut() {
                    Some((unit, ended)) if !*ended => {
                        unit.push(chunk);
                        *ended = ends;
                    }
                    _ => units.push((vec![chunk], ends)),
                }
            }
        }
        units
    }

    /// A line; one that is wider than its room goes on below, with its chords.
    pub(super) fn lyrics(&self, pieces: &[LyricPiece]) -> El {
        let ink = self.kit.c.text_base;
        if pieces.iter().all(|piece| piece.over.is_none()) {
            let words: String = pieces.iter().map(|piece| piece.words.as_str()).collect();
            return text(shown(&words, self.room))
                .readable_by(ink)
                .font(self.body)
                .color(ink)
                .wrap()
                .self_stretch();
        }
        let letters = letters_of(self.body);
        let bold = letters_of(self.chord);
        let size = self.body.size;
        let space = letters(" ", size).max(0.25 * size);
        // Chords without words stand apart from each other as words do, only further.
        let alone = pieces.iter().all(|piece| piece.words.trim().is_empty());
        let gap = if alone { 1.6 * size } else { 0.4 * size };
        let units = self.units(pieces).into_iter().map(|(chunks, ends)| {
            let count = chunks.len();
            let chunks: Vec<_> = chunks
                .into_iter()
                .enumerate()
                .map(|(at, chunk)| {
                    let within = at + 1 < count;
                    let mut words = chunk.words;
                    let mut part = if within || !ends { WORDS } else { LAST };
                    if let Some(over) = &chunk.over {
                        let wider = bold(over, size) + gap > letters(&words, size) + space;
                        // The word goes on only behind the chord: a hyphen keeps it together.
                        if within && wider && words.ends_with(char::is_alphabetic) {
                            words.push('-');
                            part = JOINED;
                        }
                    }
                    self.chunk(chunk.over, (words, part), gap, alone)
                })
                .collect();
            let unit = row().items_end().max_w_full().children(chunks);
            if ends && !alone { unit.pr(space) } else { unit }
        });
        let units: Vec<_> = units.collect();
        row()
            .self_stretch()
            .min_w(0.0)
            .flex_wrap()
            .items_end()
            .children(units)
            .a11y_hidden()
    }

    fn chunk(
        &self,
        over: Option<String>,
        (words, part): (String, &'static str),
        gap: f32,
        alone: bool,
    ) -> El {
        let over = over.map(|over| {
            let over = self.line(over, self.chord, self.kit.c.text_accent);
            // Nothing is selected of an empty text below it, so the chord stands for the space too.
            let before_space = alone || (words.is_empty() && part == LAST);
            over.key(if before_space { ALONE } else { CHORD }).pr(gap)
        });
        // A chord at the end of a line has no words below it, but its place is kept.
        let words = (!alone).then(|| self.line(words, self.body, self.kit.c.text_base).key(part));
        col().min_w(0.0).max_w_full().children(over).children(words)
    }

    fn line(&self, words: String, style: TextStyle, color: Color) -> El {
        text(words)
            .readable_by(color)
            .font(style)
            .color(color)
            .wrap()
            .min_w(0.0)
    }

    /// Chords by their bars. All beats of the song are equally wide, so that they stand below each
    /// other.
    pub(super) fn grid(&self, cells: &[GridCell], wide: f32) -> El {
        let mut bars: Vec<Vec<El>> = vec![Vec::new()];
        let quiet = self.kit.c.text_muted;
        for cell in cells {
            let (words, style, color) = match cell {
                GridCell::Edge(edge) => {
                    let edge = self.line(edge.clone(), self.code, quiet).key(BEAT);
                    let gap = measures(self.kit).space.control;
                    // A bar begins with its line, so that a new line of the page does, too.
                    bars.push(vec![edge.pr(gap)]);
                    continue;
                }
                GridCell::Chord(chord) => {
                    (chord.name(self.naming), self.chord, self.kit.c.text_accent)
                }
                GridCell::Beat => (STROKE.to_owned(), self.body, quiet),
                GridCell::Words(words) => {
                    (shown(words, self.room), self.body, self.kit.c.text_base)
                }
            };
            let cell = self.line(words, style, color).min_w(wide);
            if let Some(bar) = bars.last_mut() {
                let cell = cell.key(format!("{BEAT}-{}", bar.len()));
                bar.push(cell);
            }
        }
        let bars = bars.into_iter().filter(|bar| !bar.is_empty());
        let bars = bars.map(|bar| row().items_center().shrink_by(0.0).children(bar));
        let bars: Vec<_> = bars.collect();
        row()
            .self_stretch()
            .min_w(0.0)
            .flex_wrap()
            .children(bars)
            .a11y_hidden()
    }

    /// How wide a beat has to be for the chords of these lines.
    pub(super) fn beat<'c>(&self, cells: impl Iterator<Item = &'c GridCell>) -> f32 {
        let letters = letters_of(self.chord);
        let size = self.body.size;
        let wide = cells.map(|cell| match cell {
            GridCell::Chord(chord) => letters(&chord.name(self.naming), size),
            _ => 0.0,
        });
        wide.fold(size, f32::max) + 0.8 * size
    }

    pub(super) fn said_grid(&self, cells: &[GridCell]) -> String {
        let said = cells.iter().filter_map(|cell| match cell {
            GridCell::Chord(chord) => Some(self.words.say(chord, self.naming)),
            GridCell::Words(words) => Some(words.clone()),
            _ => None,
        });
        said.collect::<Vec<_>>().join(", ")
    }

    /// Text as it is written, with letters of the same width.
    pub(super) fn as_written(&self, line: &str) -> El {
        // Spaces at its start hold it in line with the others.
        let blank = line.len() - line.trim_start().len();
        let words = format!(
            "{}{}",
            line[..blank].replace('\t', "    "),
            shown(line, self.room)
        );
        text(words)
            .readable(self.kit)
            .font(self.code)
            .color(self.kit.c.text_base)
            .single_line()
    }
}
