//! `ChordDiagram`: how the fingers stand on the strings.

use crate::view::tokens::Readable;
use rune::{El, col, text};
use rune_kit::Kit;

use super::Look;
use crate::model::chords::{Chord, Fingering, Naming, Tuning, diagram};
use crate::view::messages::ChordMessages;
use crate::view::render::sheet;
use crate::view::tokens::measures;

/// A picture of the strings from above with the fingers as dots, a ring over a string that sounds as it
/// is tuned and a cross over one that is not played. It is as large as it needs to be.
///
/// ```
/// use rune_kit_extended::model::chords::{Chord, Fingering, Tuning};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::chords::ChordDiagram;
/// let chord: Chord = "Am".parse()?;
/// if let Some(fingering) = Fingering::known(&chord, &Tuning::guitar()) {
///     let _view = ChordDiagram::new(&fingering).chord(&chord).build("am", &Kit::neutral(false));
/// }
/// # Ok::<(), rune_kit_extended::model::chords::ChordError>(())
/// ```
#[must_use = "build gives the element"]
#[derive(Clone, Debug)]
pub struct ChordDiagram {
    fingering: Fingering,
    chord: Option<Chord>,
    naming: Naming,
    strings: Option<Tuning>,
    left_handed: bool,
}

impl ChordDiagram {
    /// A picture without a name.
    pub fn new(fingering: &Fingering) -> ChordDiagram {
        ChordDiagram {
            fingering: fingering.clone(),
            chord: None,
            naming: Naming::default(),
            strings: None,
            left_handed: false,
        }
    }

    /// The chord whose name stands above.
    pub fn chord(mut self, chord: &Chord) -> Self {
        self.chord = Some(chord.clone());
        self
    }

    /// How the notes are called.
    pub fn naming(mut self, naming: Naming) -> Self {
        self.naming = naming;
        self
    }

    /// Writes the notes of the open strings below them.
    pub fn strings(mut self, tuning: &Tuning) -> Self {
        self.strings = Some(tuning.clone());
        self
    }

    /// Whether the lowest string stands at the right, for who plays with the left hand.
    pub fn left_handed(mut self, left_handed: bool) -> Self {
        self.left_handed = left_handed;
        self
    }

    /// The element.
    pub fn build(self, key: impl Into<String>, kit: &Kit) -> El {
        let look = Look::of(kit);
        let words = kit.ext::<ChordMessages>();
        let names: Vec<String> = self
            .strings
            .iter()
            .flat_map(Tuning::notes)
            .map(|note| note.name(self.naming))
            .collect();
        let drawn = diagram(&self.fingering, &names, self.left_handed, look.metrics);
        let fingers = words.say_fingers(&self.fingering);
        let name = match &self.chord {
            Some(chord) => words.say(chord, self.naming),
            None => words.fingering.clone(),
        };
        let title = self.chord.map(|chord| {
            text(chord.name(self.naming))
                .readable_by(look.over)
                .font(rune::TextStyle {
                    weight: 600.0,
                    ..look.font
                })
                .color(look.over)
                .single_line()
                .a11y_hidden()
        });
        col()
            .key(key.into())
            .role("img")
            .label(format!("{name}: {fingers}"))
            .shrink_by(0.0)
            .items_center()
            .gap(measures(kit).space.hairline)
            .children(title)
            .child(sheet(drawn, look.font, look.color()))
    }
}
