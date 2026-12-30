//! A line of a song that shows which chords stand in which bar.

use super::{Chord, Naming};

/// One cell of such a line.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GridCell {
    /// The line between two bars: `|`, or one that ends the song or a part that is played again.
    Edge(String),
    /// A chord on this beat.
    Chord(Chord),
    /// A beat on which the chord goes on.
    Beat,
    /// Anything else, such as `%` for a bar like the one before.
    Words(String),
}

/// The cells of a line, which are set apart by spaces.
pub(super) fn read(line: &str, naming: Naming) -> Vec<GridCell> {
    let edge =
        |word: &str| word.contains('|') && word.chars().all(|c| "|:.1234567890<>".contains(c));
    let cells = line.split_whitespace().map(|word| match word {
        "." => GridCell::Beat,
        word if edge(word) => GridCell::Edge(word.to_owned()),
        word => match Chord::parse(word, naming) {
            Ok(chord) => GridCell::Chord(chord),
            Err(_) => GridCell::Words(word.to_owned()),
        },
    });
    cells.collect()
}
