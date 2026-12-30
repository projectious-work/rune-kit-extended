//! A line of a song: words with chords over the syllables where they begin.

use rune::{Color, El, TextStyle, col, row, text};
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
                    if let Some(over) = &chunk.over {
                        let wider = bold(over, size) + gap > letters(&words, size) + space;
                        // The word goes on only behind the chord: a hyphen keeps it together.
                        if within && wider && words.ends_with(char::is_alphabetic) {
                            words.push('-');
                        }
                    }
                    self.chunk(chunk.over, words, gap, alone)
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

    fn chunk(&self, over: Option<String>, words: String, gap: f32, alone: bool) -> El {
        let over = over.map(|over| self.line(over, self.chord, self.kit.c.text_accent).pr(gap));
        // A chord at the end of a line has no words below it, but its place is kept.
        let words = (!alone).then(|| self.line(words, self.body, self.kit.c.text_base));
        col().min_w(0.0).max_w_full().children(over).children(words)
    }

    fn line(&self, words: String, style: TextStyle, color: Color) -> El {
        text(words).font(style).color(color).wrap().min_w(0.0)
    }

    /// Chords by their bars. All beats of the song are equally wide, so that they stand below each
    /// other.
    pub(super) fn grid(&self, cells: &[GridCell], wide: f32) -> El {
        let mut bars: Vec<Vec<El>> = vec![Vec::new()];
        let quiet = self.kit.c.text_muted;
        for cell in cells {
            let (words, style, color) = match cell {
                GridCell::Edge(edge) => {
                    let edge = self.line(edge.clone(), self.code, quiet);
                    let gap = measures(self.kit).space.control;
                    // A bar begins with its line, so that a new line of the page does, too.
                    bars.push(vec![edge.pr(gap)]);
                    continue;
                }
                GridCell::Chord(chord) => {
                    (chord.name(self.naming), self.chord, self.kit.c.text_accent)
                }
                GridCell::Beat => ("·".to_owned(), self.body, quiet),
                GridCell::Words(words) => {
                    (shown(words, self.room), self.body, self.kit.c.text_base)
                }
            };
            let cell = self.line(words, style, color).min_w(wide);
            if let Some(bar) = bars.last_mut() {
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
            .font(self.code)
            .color(self.kit.c.text_base)
            .single_line()
    }
}
