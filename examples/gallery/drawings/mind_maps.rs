//! The page `mind-maps`: a year in the garden with ideas for later, and what a lecture is about. Each is
//! drawn from the text beside it.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::Mindmap;
use rune_kit_extended::view::patterns::SourceDraft;

use super::written::Written;
use super::{Goal, Sample, Shelf, Source};

const GARDEN: &str = r#"Garden year
  Spring
    Sow lettuce
    Prune roses
    Turn compost {.quiet}
    Plant potatoes
  Summer
    Water early
    Tomatoes
      Side shoots
      Tie up
      Feed
    Pick berries
    Straw\-berry runners
  Autumn
    Apple harvest
    Plant bulbs
    Rake leaves
  Winter
    Plan beds
    Feed birds
    Order seeds
    # Ideas for later are paler.
    Build a green\-house {.quiet}
"#;

const LECTURE: &str = r#"How sound works
  Waves
    Pitch
    Loudness
    Speed
  The ear
    Eardrum
    Cochlea
    Hearing nerve
  Instru\-ments
    Strings
    Pipes
    Drums
    Bells
"#;

struct Maps {
    samples: [Sample; 2],
    texts: [Written; 2],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let (mut garden, state) = Written::new::<Mindmap>("mind-maps", GARDEN)?;
    garden.draft = garden.draft.with_help();
    let (lecture, second) = Written::new::<Mindmap>("mind-lecture", LECTURE)?;
    Some(Box::new(Maps {
        samples: [
            Sample::new("Garden year", state),
            Sample::new("Lecture", second),
        ],
        texts: [garden, lecture],
    }))
}

impl Shelf for Maps {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn source(&self, shown: usize) -> Option<Source<'_>> {
        Some(self.texts.get(shown)?.source())
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        Some(&mut self.texts.get_mut(shown)?.draft)
    }

    fn moved(&mut self, shown: usize, part: &Id, to: Goal<'_>) -> bool {
        let text = self.texts.get_mut(shown);
        text.is_some_and(|text| text.moved(part, to))
    }

    fn typed(&mut self, shown: usize) -> Option<String> {
        let drawn = self.texts[shown].draw(&mut self.samples[shown].state);
        drawn.then(|| super::HOW.into())
    }
}
