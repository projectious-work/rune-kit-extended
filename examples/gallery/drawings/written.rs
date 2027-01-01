//! Drawings that are made from a text beside them, for the pages that do nothing else with it.

use rune_kit_extended::model::base::{SourceHint, SourceOption};
use rune_kit_extended::model::drawing::{
    FeynmanDiagram, Figure, NotationError, Picture, QuantumCircuit, Sets,
};
use rune_kit_extended::view::graph::DrawingState;
use rune_kit_extended::view::patterns::SourceDraft;

use super::{Sample, Shelf, Source};

/// The texts of the gallery are English.
pub(super) fn say(text: &str) -> String {
    text.to_owned()
}

/// A kind of drawing with its notation.
pub(super) trait Notation: Picture + Sized + 'static {
    /// The name of the text.
    const LABEL: &'static str;
    /// Reads a text.
    const READ: fn(&str) -> Result<Self, NotationError>;
    /// What can stand at the caret.
    const SUGGEST: fn(&str, usize) -> Vec<SourceOption>;
    /// The help.
    const GUIDE: fn() -> Vec<SourceHint>;
}

impl Notation for FeynmanDiagram {
    const LABEL: &'static str = "Points and particles";
    const READ: fn(&str) -> Result<Self, NotationError> = FeynmanDiagram::parse;
    const SUGGEST: fn(&str, usize) -> Vec<SourceOption> =
        |text, caret| FeynmanDiagram::suggest(text, caret, &say);
    const GUIDE: fn() -> Vec<SourceHint> = || FeynmanDiagram::hints(&say);
}

impl Notation for QuantumCircuit {
    const LABEL: &'static str = "Wires and steps";
    const READ: fn(&str) -> Result<Self, NotationError> = QuantumCircuit::parse;
    const SUGGEST: fn(&str, usize) -> Vec<SourceOption> =
        |text, caret| QuantumCircuit::suggest(text, caret, &say);
    const GUIDE: fn() -> Vec<SourceHint> = || QuantumCircuit::hints(&say);
}

impl Notation for Figure {
    const LABEL: &'static str = "Points and lines";
    const READ: fn(&str) -> Result<Self, NotationError> = Figure::parse;
    const SUGGEST: fn(&str, usize) -> Vec<SourceOption> =
        |text, caret| Figure::suggest(text, caret, &say);
    const GUIDE: fn() -> Vec<SourceHint> = || Figure::hints(&say);
}

impl Notation for Sets {
    const LABEL: &'static str = "Sets and regions";
    const READ: fn(&str) -> Result<Self, NotationError> = Sets::parse;
    const SUGGEST: fn(&str, usize) -> Vec<SourceOption> =
        |text, caret| Sets::suggest(text, caret, &say);
    const GUIDE: fn() -> Vec<SourceHint> = || Sets::hints(&say);
}

/// The text of one drawing.
struct Written {
    label: &'static str,
    draft: SourceDraft,
    /// Reads the text and shows what it says.
    draw: fn(&str, &mut DrawingState) -> Result<(), NotationError>,
    suggest: fn(&str, usize) -> Vec<SourceOption>,
    guide: fn() -> Vec<SourceHint>,
}

fn draw<T: Notation>(text: &str, state: &mut DrawingState) -> Result<(), NotationError> {
    state.set_picture(T::READ(text)?);
    Ok(())
}

/// A page whose drawings are all made from texts.
#[derive(Default)]
pub(super) struct Texts {
    samples: Vec<Sample>,
    written: Vec<Written>,
}

impl Texts {
    /// The same with one more drawing. A text of the gallery without a mistake is never refused.
    pub(super) fn with<T: Notation>(
        mut self,
        name: &'static str,
        key: &str,
        text: &str,
    ) -> Option<Texts> {
        let picture = T::READ(text).ok()?;
        self.samples
            .push(Sample::new(name, DrawingState::new(key, picture)));
        self.written.push(Written {
            label: T::LABEL,
            draft: SourceDraft::new(text).with_help(),
            draw: draw::<T>,
            suggest: T::SUGGEST,
            guide: T::GUIDE,
        });
        Some(self)
    }
}

impl Shelf for Texts {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn source(&self, shown: usize) -> Option<Source<'_>> {
        let written = self.written.get(shown)?;
        Some(Source {
            label: written.label,
            draft: &written.draft,
            suggest: written.suggest,
            guide: (written.guide)(),
        })
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        Some(&mut self.written.get_mut(shown)?.draft)
    }

    fn typed(&mut self, shown: usize) -> Option<String> {
        let written = self.written.get_mut(shown)?;
        let read = (written.draw)(written.draft.text(), &mut self.samples[shown].state);
        let mistake = read.err().map(|error| error.mistake(&say));
        let good = mistake.is_none();
        written.draft.set_mistake(mistake);
        good.then(|| "Drawn from the text".into())
    }
}
