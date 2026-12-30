//! The page `mind-maps`: a year in the garden with ideas for later, and what a lecture is about.

use rune_kit_extended::model::drawing::Mindmap;
use rune_kit_extended::model::graph::TreeItem;
use rune_kit_extended::view::graph::DrawingState;

use super::{Sample, Shelf};

/// Identity, name and the concept that it hangs on. A soft hyphen marks where a word may break.
const GARDEN: [(&str, &str, &str); 23] = [
    ("garden", "Garden year", ""),
    ("spring", "Spring", "garden"),
    ("lettuce", "Sow lettuce", "spring"),
    ("roses", "Prune roses", "spring"),
    ("compost", "Turn compost", "spring"),
    ("potatoes", "Plant potatoes", "spring"),
    ("summer", "Summer", "garden"),
    ("water", "Water early", "summer"),
    ("berries", "Pick berries", "summer"),
    ("runners", "Straw\u{AD}berry runners", "summer"),
    ("tomatoes", "Tomatoes", "summer"),
    ("shoots", "Side shoots", "tomatoes"),
    ("tie", "Tie up", "tomatoes"),
    ("feed", "Feed", "tomatoes"),
    ("autumn", "Autumn", "garden"),
    ("apples", "Apple harvest", "autumn"),
    ("bulbs", "Plant bulbs", "autumn"),
    ("leaves", "Rake leaves", "autumn"),
    ("winter", "Winter", "garden"),
    ("beds", "Plan beds", "winter"),
    ("birds", "Feed birds", "winter"),
    ("seeds", "Order seeds", "winter"),
    ("house", "Build a green\u{AD}house", "winter"),
];

const LECTURE: [(&str, &str, &str); 14] = [
    ("sound", "How sound works", ""),
    ("wave", "Waves", "sound"),
    ("pitch", "Pitch", "wave"),
    ("loud", "Loudness", "wave"),
    ("speed", "Speed", "wave"),
    ("ear", "The ear", "sound"),
    ("drum", "Eardrum", "ear"),
    ("snail", "Cochlea", "ear"),
    ("nerve", "Hearing nerve", "ear"),
    ("tools", "Instru\u{AD}ments", "sound"),
    ("strings", "Strings", "tools"),
    ("pipes", "Pipes", "tools"),
    ("skins", "Drums", "tools"),
    ("bells", "Bells", "tools"),
];

struct Maps {
    samples: [Sample; 2],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    // Ideas for later are pale.
    let garden = map(&GARDEN)?.quiet("house").quiet("compost");
    let samples = [
        Sample::new("Garden year", DrawingState::new("mind-garden", garden)),
        Sample::new("Lecture", DrawingState::new("mind-lecture", map(&LECTURE)?)),
    ];
    Some(Box::new(Maps { samples }))
}

fn map(concepts: &[(&str, &str, &str)]) -> Option<Mindmap> {
    let items = concepts.iter().map(|(id, name, above)| {
        let item = TreeItem::new(*id, *name);
        if above.is_empty() {
            item
        } else {
            item.below(*above)
        }
    });
    Mindmap::new(items.collect()).ok()
}

impl Shelf for Maps {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }
}
