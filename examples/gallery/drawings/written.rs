//! A drawing that is made from the text beside it (`diagram-texts@v1`, `figure-texts@v1`,
//! `tikz-reader@v1`).

use std::ops::Range;

use rune_kit_extended::model::base::{Id, SourceHint, SourceOption};
use rune_kit_extended::model::drawing::{
    Chain, CommutativeDiagram, EntityDiagram, FeynmanDiagram, Figure, Mindmap, NotationError,
    PetriNet, Picture, Proof, QuantumCircuit, Sets, Tikz,
};
use rune_kit_extended::view::graph::DrawingState;
use rune_kit_extended::view::patterns::SourceDraft;

use super::{Goal, Sample, Shelf, Source};

/// The texts of the gallery are English.
pub(super) fn say(text: &str) -> String {
    text.to_owned()
}

/// A kind of drawing that has a text.
pub(super) trait Notation: Picture + Sized + 'static {
    /// The name of the text for the user.
    const LABEL: &'static str;

    fn read(text: &str) -> Result<Self, NotationError>;
    /// The first thing in the text that the drawing does not show.
    fn left_out(&self) -> Option<NotationError> {
        None
    }
    fn options(text: &str, caret: usize) -> Vec<SourceOption>;
    fn help() -> Vec<SourceHint>;
    /// The change of the text that moves a part; none where nothing has a place of its own.
    fn moved(text: &str, part: &Id, to: Goal<'_>) -> Option<Change>;
}

/// The bytes to replace, and by what.
type Change = (Range<usize>, String);

macro_rules! notations {
    ($($kind:ident $label:literal $($way:ident $moved:ident)?,)*) => {$(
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

            fn moved(_text: &str, _part: &Id, _to: Goal<'_>) -> Option<Change> {
                $(if let Goal::$way(to) = _to {
                    return $kind::$moved(_text, _part, to);
                })?
                None
            }
        }
    )*};
}

notations! {
    PetriNet "Places, transitions and arcs" By moved,
    Mindmap "Concepts" Onto moved_onto,
    EntityDiagram "Entities and relations",
    Chain "Steps",
    Proof "Statements",
    CommutativeDiagram "Objects and arrows" By moved,
    FeynmanDiagram "Points and particles" By moved,
    QuantumCircuit "Wires and steps",
    Figure "Points and lines" By moved,
    Sets "Sets and regions" Onto moved_onto,
}

impl Notation for Tikz {
    const LABEL: &'static str = "Code of TikZ";

    fn read(text: &str) -> Result<Tikz, NotationError> {
        Tikz::parse(text)
    }

    fn left_out(&self) -> Option<NotationError> {
        Tikz::left_out(self).first().cloned()
    }

    fn options(text: &str, caret: usize) -> Vec<SourceOption> {
        Tikz::suggest(text, caret, &str::to_owned)
    }

    fn help() -> Vec<SourceHint> {
        Tikz::hints(&str::to_owned)
    }

    fn moved(_: &str, _: &Id, _: Goal<'_>) -> Option<Change> {
        None
    }
}

/// The text of one drawing.
pub(super) struct Written {
    label: &'static str,
    pub(super) draft: SourceDraft,
    draw: fn(&str, &mut DrawingState) -> Result<Option<NotationError>, NotationError>,
    suggest: fn(&str, usize) -> Vec<SourceOption>,
    help: fn() -> Vec<SourceHint>,
    moved: fn(&str, &Id, Goal<'_>) -> Option<Change>,
}

impl Written {
    /// The text with the state of its drawing, which has this key; none if the text has a mistake.
    pub(super) fn new<T: Notation>(key: &str, text: &str) -> Option<(Written, DrawingState)> {
        let state = DrawingState::new(key, T::read(text).ok()?);
        let written = Written {
            label: T::LABEL,
            draft: SourceDraft::new(text),
            draw: |text, state| {
                let picture = T::read(text)?;
                let left_out = picture.left_out();
                state.set_picture(picture);
                Ok(left_out)
            },
            suggest: T::options,
            help: T::help,
            moved: T::moved,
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

    /// Writes where the user dragged a part to, as one step of undo. `false` if it cannot go there.
    pub(super) fn moved(&mut self, part: &Id, to: Goal<'_>) -> bool {
        let change = (self.moved)(self.draft.text(), part, to);
        change.is_some_and(|(range, by)| self.draft.replace(range, &by))
    }

    /// Draws the text as it is now; `false` if it has a mistake, which the editor says then.
    pub(super) fn draw(&mut self, state: &mut DrawingState) -> bool {
        let drawn = (self.draw)(self.draft.text(), state);
        let good = drawn.is_ok();
        let mistake = match drawn {
            Ok(left_out) => left_out.map(|error| error.mistake(&str::to_owned).still_drawn()),
            Err(error) => Some(error.mistake(&str::to_owned)),
        };
        self.draft.set_mistake(mistake);
        good
    }
}

/// A page whose drawings are all made from texts, with the help beside them.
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
        let (mut written, state) = Written::new::<T>(key, text)?;
        written.draft = written.draft.with_help();
        self.samples.push(Sample::new(name, state));
        self.written.push(written);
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
        self.written.get(shown).map(Written::source)
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        Some(&mut self.written.get_mut(shown)?.draft)
    }

    fn typed(&mut self, shown: usize) -> Option<String> {
        let good = self
            .written
            .get_mut(shown)?
            .draw(&mut self.samples[shown].state);
        good.then(|| "Drawn from the text".into())
    }

    fn moved(&mut self, shown: usize, part: &Id, to: Goal<'_>) -> bool {
        let text = self.written.get_mut(shown);
        text.is_some_and(|text| text.moved(part, to))
    }

    /// Points, regions and entries have numbers and words in front that no user knows.
    fn named(&self, shown: usize, part: &str) -> String {
        let text = self.written.get(shown).map_or("", |own| own.draft.text());
        let (kind, rest) = part.split_once('/').unwrap_or(("", part));
        let number = rest.parse::<usize>().unwrap_or_default();
        let name = match kind {
            "entry" => rest.split('\n').next().map(str::to_owned),
            "point" => Figure::parse(text).ok().and_then(|figure| {
                let point = figure.points().get(number)?;
                Some(point.shown_name().to_owned())
            }),
            "region" => Sets::parse(text).ok().map(|sets| {
                let items = sets.items().iter().enumerate();
                let own = items.filter(|(at, _)| number & (1 << at) != 0);
                let names: Vec<_> = own.map(|(_, item)| item.name()).collect();
                match names.as_slice() {
                    [] => "in no set".to_owned(),
                    names => format!("in {}", names.join(" and ")),
                }
            }),
            _ => None,
        };
        name.unwrap_or_else(|| part.to_owned())
    }
}
