//! The notation of `ChordPro`: chords in brackets within the words, directives in braces.

use super::song::MOST_HINTS;
use super::{
    Chord, ChordError, ChordMark, Detail, Fingering, Hint, HintKind, LyricPiece, MOST_BYTES,
    MOST_CHORDS, MOST_LINES, MOST_NOTES, Naming, Section, SectionKind, Song, SongLine, Stop, Tab,
    grid,
};

/// Directives that only say how a page of paper looks.
const LAYOUT: [&str; 34] = [
    "new_page",
    "np",
    "new_physical_page",
    "npp",
    "new_song",
    "ns",
    "column_break",
    "colb",
    "columns",
    "col",
    "pagetype",
    "grid",
    "g",
    "no_grid",
    "ng",
    "titles",
    "diagrams",
    "chordfont",
    "cf",
    "chordsize",
    "cs",
    "chordcolour",
    "textfont",
    "tf",
    "textsize",
    "ts",
    "textcolour",
    "tabfont",
    "tabsize",
    "tabcolour",
    "sorttitle",
    "sortartist",
    "tag",
    "image",
];

fn detail(name: &str) -> Option<Detail> {
    Some(match name {
        "title" | "t" => Detail::Title,
        "subtitle" | "st" => Detail::Subtitle,
        "artist" => Detail::Artist,
        "composer" => Detail::Composer,
        "lyricist" => Detail::Lyricist,
        "arranger" => Detail::Arranger,
        "copyright" => Detail::Copyright,
        "album" => Detail::Album,
        "year" => Detail::Year,
        "key" => Detail::Key,
        "time" => Detail::Time,
        "tempo" => Detail::Tempo,
        "duration" => Detail::Duration,
        "capo" => Detail::Capo,
        _ => return None,
    })
}

/// The section that a directive begins.
pub(super) fn begins(name: &str) -> Option<SectionKind> {
    Some(match name {
        "sov" | "start_of_verse" => SectionKind::Verse,
        "soc" | "start_of_chorus" => SectionKind::Chorus,
        "sob" | "start_of_bridge" => SectionKind::Bridge,
        "sot" | "start_of_tab" => SectionKind::Tab,
        "sog" | "start_of_grid" => SectionKind::Grid,
        _ => SectionKind::Other(name.strip_prefix("start_of_")?.replace('_', " ")),
    })
}

fn ends(name: &str) -> bool {
    matches!(name, "eov" | "eoc" | "eob" | "eot" | "eog") || name.starts_with("end_of_")
}

/// The name of a section: the text of the directive, or what stands behind `label=`.
fn label(kind: &SectionKind, value: &str) -> String {
    let Some((_, rest)) = value.split_once("label=") else {
        // A grid may have its shape there, such as "1+4x2+4".
        let shape =
            *kind == SectionKind::Grid && value.chars().all(|c| "0123456789+x ".contains(c));
        return if shape {
            String::new()
        } else {
            value.to_owned()
        };
    };
    let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''));
    let text = match quote {
        Some(quote) => rest[1..].split(quote).next(),
        None => rest.split_whitespace().next(),
    };
    text.unwrap_or_default().to_owned()
}

struct Reader {
    naming: Naming,
    song: Song,
    /// The section that is being read, whether a directive opened it, and on which line.
    open: Option<(Section, bool, usize)>,
    /// The lines of the tablature that is being read, and where each stands in the text.
    tab: String,
    tab_lines: Vec<usize>,
    line: usize,
    chords: usize,
    notes: usize,
    steps: i32,
    /// The key as the text names it.
    key: Option<Chord>,
}

impl Reader {
    /// A chord, moved as the text says: with the spelling that the key gets, if there is one.
    fn read_chord(&self, text: &str) -> Option<Chord> {
        let chord = Chord::parse(text, self.naming).ok()?;
        Some(match &self.key {
            _ if self.steps == 0 => chord,
            Some(key) => chord.moved(key.way(self.steps)),
            None => chord.transposed(self.steps),
        })
    }

    /// Moves the key with the chords, as long as none of them stands before it.
    fn move_key(&mut self) {
        if let (Some(key), 0) = (&self.key, self.chords) {
            self.song.key = Some(key.transposed(self.steps));
        }
    }

    fn hint(&mut self, line: usize, kind: HintKind) {
        if self.song.hints.len() < MOST_HINTS {
            self.song.hints.push(Hint { line, kind });
        }
    }

    fn close(&mut self) -> Result<(), ChordError> {
        let Some((mut section, _, line)) = self.open.take() else {
            return Ok(());
        };
        if section.kind == SectionKind::Tab {
            let text = std::mem::take(&mut self.tab);
            let places = std::mem::take(&mut self.tab_lines);
            match Tab::parse(&text) {
                Ok(tab) => {
                    self.notes += tab.count();
                    if self.notes > MOST_NOTES {
                        return Err(ChordError::TooLong);
                    }
                    section.lines.push(SongLine::Tab(tab));
                }
                Err(error) => {
                    let error = shifted(error, &places);
                    self.hint(line, HintKind::Tab(error));
                    let lines = text.lines().map(|l| SongLine::AsWritten(l.to_owned()));
                    section.lines.extend(lines);
                }
            }
        }
        let is_free = |line: &SongLine| matches!(line, SongLine::Lyrics(p) if p.is_empty());
        while section.lines.last().is_some_and(is_free) {
            section.lines.pop();
        }
        let recalls = section.kind == SectionKind::Recall;
        if recalls || !section.lines.is_empty() || !section.label.is_empty() {
            self.song.sections.push(section);
        }
        Ok(())
    }

    fn begin(&mut self, kind: SectionKind, label: String, named: bool) {
        let section = Section {
            kind,
            label,
            lines: Vec::new(),
        };
        self.open = Some((section, named, self.line));
    }

    fn push(&mut self, line: SongLine) {
        if self.open.is_none() {
            self.begin(SectionKind::Plain, String::new(), false);
        }
        if let Some((section, ..)) = &mut self.open {
            section.lines.push(line);
        }
    }

    fn chord(&mut self, text: &str) -> Result<ChordMark, ChordError> {
        self.chords += 1;
        if self.chords > MOST_CHORDS {
            return Err(ChordError::TooLong);
        }
        if let Some(words) = text.strip_prefix('*') {
            return Ok(ChordMark::Words(words.to_owned()));
        }
        let Some(chord) = self.read_chord(text) else {
            // "No chord" is no mistake.
            let none = text.replace(['.', ' '], "").to_ascii_uppercase();
            if !matches!(none.as_str(), "NC" | "N" | "") {
                self.hint(self.line, HintKind::Chord(text.to_owned()));
            }
            return Ok(ChordMark::Words(text.to_owned()));
        };
        Ok(ChordMark::Chord(chord))
    }

    fn lyrics(&mut self, line: &str) -> Result<SongLine, ChordError> {
        let mut pieces: Vec<LyricPiece> = Vec::new();
        let mut rest = line;
        while !rest.is_empty() {
            let bracket = rest.find('[');
            let words = &rest[..bracket.unwrap_or(rest.len())];
            let closed = bracket.and_then(|at| rest[at + 1..].split_once(']'));
            // A bracket without its partner is a sign like any other.
            let Some((name, after)) = closed else {
                add(&mut pieces, rest);
                break;
            };
            if !words.is_empty() {
                add(&mut pieces, words);
            }
            let over = Some(self.chord(name.trim())?);
            pieces.push(LyricPiece {
                over,
                words: String::new(),
            });
            rest = after;
        }
        Ok(SongLine::Lyrics(pieces))
    }

    fn directive(&mut self, text: &str) -> Result<(), ChordError> {
        let text = text.trim();
        let end = text.find([':', ' ', '\t']).unwrap_or(text.len());
        let name = text[..end].to_ascii_lowercase();
        let value = text[end..].trim_start_matches([':', ' ', '\t']).trim();
        if name == "meta" {
            let (name, value) = value.split_once([' ', ':']).unwrap_or((value, ""));
            // Nobody has to know every kind of data.
            if let Some(kind) = detail(&name.to_ascii_lowercase()) {
                self.known(kind, value.trim());
            }
            return Ok(());
        }
        if let Some(kind) = detail(&name) {
            self.known(kind, value);
        } else if let Some(kind) = begins(&name) {
            self.unclosed();
            self.close()?;
            let label = label(&kind, value);
            self.begin(kind, label, true);
        } else if ends(&name) {
            self.close()?;
        } else {
            self.other(&name, value)?;
        }
        Ok(())
    }

    /// Says that the section that is open has no end, if a directive opened it.
    fn unclosed(&mut self) {
        if let Some((_, true, line)) = self.open {
            self.hint(line, HintKind::NotClosed);
        }
    }

    fn other(&mut self, name: &str, value: &str) -> Result<(), ChordError> {
        match name {
            "comment" | "c" | "ci" | "cb" | "comment_italic" | "comment_box" | "highlight" => {
                self.push(SongLine::Comment(value.to_owned()));
            }
            "chorus" => {
                self.unclosed();
                self.close()?;
                let label = label(&SectionKind::Recall, value);
                self.begin(SectionKind::Recall, label, false);
                self.close()?;
            }
            "transpose" => {
                let steps = value.parse::<i32>().unwrap_or(0);
                self.steps = steps.clamp(-24, 24);
                self.move_key();
            }
            "define" | "chord" => self.define(name, value),
            name if LAYOUT.contains(&name) || name.starts_with("x_") => {}
            name => self.hint(self.line, HintKind::Directive(name.to_owned())),
        }
        Ok(())
    }

    fn known(&mut self, kind: Detail, value: &str) {
        if value.is_empty() {
            return;
        }
        if kind == Detail::Key && self.key.is_none() {
            self.key = Chord::parse(value, self.naming).ok();
            self.song.key.clone_from(&self.key);
            self.move_key();
        }
        self.song.details.push((kind, value.to_owned()));
    }

    /// `define: Am base-fret 1 frets x 0 2 2 1 0 fingers - - 2 3 1 -`.
    fn define(&mut self, directive: &str, value: &str) {
        let mut words = value.split_whitespace();
        let name = words.next().unwrap_or_default().trim_end_matches(':');
        let (mut base, mut stops, mut fingers) = (1u8, Vec::new(), String::new());
        let mut part = "";
        for word in words {
            match (part, word) {
                (
                    _,
                    "base-fret" | "frets" | "fingers" | "keys" | "copy" | "copyall" | "display",
                ) => {
                    part = word;
                }
                ("base-fret", _) => base = word.parse().unwrap_or(1),
                ("frets", "-1") => stops.push(Some(Stop::Muted)),
                ("frets", _) => stops.push(Stop::read(word).map(|stop| match stop {
                    Stop::Fret(f) => Stop::Fret(f.saturating_add(base.saturating_sub(1))),
                    stop => stop,
                })),
                ("fingers", _) => fingers.push_str(&word.chars().take(1).collect::<String>()),
                _ => {}
            }
        }
        // `chord: Am` alone only asks for a picture of a chord that is known.
        if directive == "chord" && stops.is_empty() {
            return;
        }
        let stops: Option<Vec<Stop>> = stops.into_iter().collect();
        let fingering = stops.and_then(|stops| Fingering::new(&stops).ok());
        match (Chord::parse(name, self.naming), fingering) {
            (Ok(chord), Some(found)) => {
                let found = found.fingers(&fingers);
                self.song.fingerings.push((chord, found));
            }
            _ => self.hint(self.line, HintKind::Fingering(name.to_owned())),
        }
    }

    fn words(&mut self, line: &str) -> Result<(), ChordError> {
        let kind = self.open.as_ref().map(|(section, ..)| section.kind.clone());
        let named = self.open.as_ref().is_some_and(|(_, named, _)| *named);
        match kind {
            Some(SectionKind::Tab) => {
                self.tab.push_str(line);
                self.tab.push('\n');
                self.tab_lines.push(self.line);
            }
            Some(SectionKind::Grid) if !line.trim().is_empty() => {
                let cells = grid::read(line, |word| self.read_chord(word));
                let count = cells
                    .iter()
                    .filter(|c| matches!(c, super::GridCell::Chord(_)));
                self.chords += count.count();
                if self.chords > MOST_CHORDS {
                    return Err(ChordError::TooLong);
                }
                self.push(SongLine::Grid(cells));
            }
            _ if !line.trim().is_empty() => {
                let line = self.lyrics(line.trim_end())?;
                self.push(line);
            }
            // A free line ends what has no name, and stays within what has one.
            Some(_) if named => self.push(SongLine::Lyrics(Vec::new())),
            _ => self.close()?,
        }
        Ok(())
    }
}

/// Puts words behind the last chord, or to the beginning of the line.
fn add(pieces: &mut Vec<LyricPiece>, words: &str) {
    match pieces.last_mut() {
        Some(last) => last.words.push_str(words),
        None => pieces.push(LyricPiece {
            over: None,
            words: words.to_owned(),
        }),
    }
}

/// A line within a tablature as a line of the whole text.
fn shifted(error: ChordError, places: &[usize]) -> ChordError {
    let of = |line: usize| places.get(line - 1).copied().unwrap_or(line);
    match error {
        ChordError::Uneven(line) => ChordError::Uneven(of(line)),
        ChordError::UnknownSign { line, sign } => ChordError::UnknownSign {
            line: of(line),
            sign,
        },
        error => error,
    }
}

pub(super) fn read(text: &str, naming: Naming) -> Result<Song, ChordError> {
    if text.len() > MOST_BYTES || text.lines().count() > MOST_LINES {
        return Err(ChordError::TooLong);
    }
    let mut reader = Reader {
        naming,
        song: Song::default(),
        open: None,
        tab: String::new(),
        tab_lines: Vec::new(),
        line: 0,
        chords: 0,
        notes: 0,
        steps: 0,
        key: None,
    };
    for (at, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        reader.line = at + 1;
        if line.starts_with('#') {
            continue;
        }
        let trimmed = line.trim();
        let directive = trimmed.strip_prefix('{').and_then(|t| t.strip_suffix('}'));
        match directive {
            Some(text) => reader.directive(text)?,
            None => reader.words(line)?,
        }
    }
    reader.unclosed();
    reader.close()?;
    if reader.song.sections.is_empty() && reader.song.details.is_empty() {
        return Err(ChordError::Empty);
    }
    Ok(reader.song)
}
