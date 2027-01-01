//! A drawing that is made from the text beside it (`diagram-texts@v1`).

use rune_kit_extended::model::base::{SourceHint, SourceOption};
use rune_kit_extended::model::drawing::{
    Chain, CommutativeDiagram, EntityDiagram, Mindmap, NotationError, PetriNet, Picture, Proof,
};
use rune_kit_extended::view::graph::DrawingState;
use rune_kit_extended::view::patterns::SourceDraft;

use super::Source;

/// A kind of drawing that has a text.
pub(super) trait Notation: Picture + Sized + 'static {
    /// The name of the text for the user.
    const LABEL: &'static str;

    fn read(text: &str) -> Result<Self, NotationError>;
    fn options(text: &str, caret: usize) -> Vec<SourceOption>;
    fn help() -> Vec<SourceHint>;
}

macro_rules! notations {
    ($($kind:ident $label:literal)*) => {$(
        impl Notation for $kind {
            const LABEL: &'static str = $label;

            fn read(text: &str) -> Result<$kind, NotationError> {
                $kind::parse(text)
            }

            fn options(text: &str, caret: usize) -> Vec<SourceOption> {
                $kind::suggest(text, caret, &str::to_owned)
            }

            fn help() -> Vec<SourceHint> {
                $kind::hints(&str::to_owned)
            }
        }
    )*};
}

notations! {
    PetriNet "Places, transitions and arcs"
    Mindmap "Concepts"
    EntityDiagram "Entities and relations"
    Chain "Steps"
    Proof "Statements"
    CommutativeDiagram "Objects and arrows"
}

/// The text of one drawing.
pub(super) struct Written {
    label: &'static str,
    pub(super) draft: SourceDraft,
    draw: fn(&str, &mut DrawingState) -> Result<(), NotationError>,
    suggest: fn(&str, usize) -> Vec<SourceOption>,
    help: fn() -> Vec<SourceHint>,
}

impl Written {
    /// The text with the state of its drawing, which has this key; none if the text has a mistake.
    pub(super) fn new<T: Notation>(key: &str, text: &str) -> Option<(Written, DrawingState)> {
        let state = DrawingState::new(key, T::read(text).ok()?);
        let written = Written {
            label: T::LABEL,
            draft: SourceDraft::new(text),
            draw: |text, state| {
                state.set_picture(T::read(text)?);
                Ok(())
            },
            suggest: T::options,
            help: T::help,
        };
        Some((written, state))
    }

    pub(super) fn source(&self) -> Source<'_> {
        Source {
            label: self.label,
            draft: &self.draft,
            suggest: self.suggest,
            guide: (self.help)(),
        }
    }

    /// Draws the text as it is now; `false` if it has a mistake, which the editor says then.
    pub(super) fn draw(&mut self, state: &mut DrawingState) -> bool {
        let mistake = (self.draw)(self.draft.text(), state).err();
        let mistake = mistake.map(|error| error.mistake(&str::to_owned));
        let good = mistake.is_none();
        self.draft.set_mistake(mistake);
        good
    }
}
