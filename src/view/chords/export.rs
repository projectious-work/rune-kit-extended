//! Tablature and songs as the subject of an export (`chart-export`): a row for each note or line.

use rune_kit::Kit;

use super::{SongState, TabState};
use crate::model::chords::{ChordMark, Detail, GridCell, Naming, SongLine};
use crate::model::export::{Sheet, SheetCell};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::ChordMessages;

fn text(text: &str) -> SheetCell {
    SheetCell::Text(text.to_owned())
}

fn count(value: usize) -> SheetCell {
    i64::try_from(value).map_or(SheetCell::Empty, SheetCell::Integer)
}

impl Exportable for TabState {
    fn export_name(&self, kit: &Kit) -> String {
        let title = Some(self.title().trim()).filter(|title| !title.is_empty());
        title.map_or_else(|| kit.ext::<ChordMessages>().tab.clone(), str::to_owned)
    }

    /// Every note with its bar, its beat, its string and its fret.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ChordMessages>();
        let columns = [
            (words.column_bar.as_str(), 8.0),
            (&words.column_beat, 8.0),
            (&words.column_chords, 14.0),
            (&words.column_string, 8.0),
            (&words.column_fret, 8.0),
            (&words.column_touch, 30.0),
        ];
        let mut out = Sheet::titled(&self.export_name(kit), columns);
        let (mut last, mut number) = (None, 0);
        for (bar, beat) in self.tab().beats() {
            number = if last == Some(bar) { number + 1 } else { 1 };
            last = Some(bar);
            for note in beat.notes() {
                let touches = note.touches().iter().map(|touch| words.touch(*touch));
                let fret = note.fret().map(|fret| SheetCell::Integer(fret.into()));
                out.rows.push(vec![
                    count(bar + 1),
                    count(number),
                    text(beat.words()),
                    count(note.string()),
                    fret.unwrap_or_else(|| text("x")),
                    text(&touches.collect::<Vec<_>>().join(", ")),
                ]);
            }
        }
        Some(out)
    }
}

/// The chords and the words of a line.
fn parts(line: &SongLine, naming: Naming) -> Option<[String; 2]> {
    Some(match line {
        SongLine::Lyrics(pieces) if pieces.is_empty() => return None,
        SongLine::Lyrics(pieces) => {
            let over = pieces.iter().filter_map(|piece| piece.over.as_ref());
            let over = over.map(|mark| match mark {
                ChordMark::Chord(chord) => chord.name(naming),
                ChordMark::Words(words) => words.clone(),
            });
            let words: String = pieces.iter().map(|piece| piece.words.as_str()).collect();
            [over.collect::<Vec<_>>().join(" "), words.trim().to_owned()]
        }
        SongLine::Comment(words) | SongLine::AsWritten(words) => [String::new(), words.clone()],
        SongLine::Grid(cells) => {
            let cells = cells.iter().map(|cell| match cell {
                GridCell::Edge(words) | GridCell::Words(words) => words.clone(),
                GridCell::Chord(chord) => chord.name(naming),
                GridCell::Beat => ".".to_owned(),
            });
            [cells.collect::<Vec<_>>().join(" "), String::new()]
        }
        // The picture of the song has it; a row has no place for it.
        SongLine::Tab(_) => return None,
    })
}

impl Exportable for SongState {
    fn export_name(&self, kit: &Kit) -> String {
        let title = self.song().detail(Detail::Title);
        title.map_or_else(|| kit.ext::<ChordMessages>().song.clone(), str::to_owned)
    }

    /// Every line with its section, its chords in the key that is shown, and its words.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ChordMessages>();
        let columns = [
            (words.column_section.as_str(), 16.0),
            (&words.column_chords, 30.0),
            (&words.column_words, 60.0),
        ];
        let mut out = Sheet::titled(&self.export_name(kit), columns);
        for section in self.shown().sections() {
            let own = Some(section.label.clone()).filter(|label| !label.is_empty());
            let name = own
                .or_else(|| words.section(&section.kind))
                .unwrap_or_default();
            let lines = section
                .lines
                .iter()
                .filter_map(|line| parts(line, self.names()));
            for [chords, lyrics] in lines {
                out.rows
                    .push(vec![text(&name), text(&chords), text(&lyrics)]);
            }
        }
        Some(out)
    }
}
