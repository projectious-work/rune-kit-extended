//! The stories of chords, tablature and songs (`chords@v1`).

use super::{Story, page};
use crate::view::chords::{story_diagrams, story_song, story_tab};

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            id: "chords.fingerings.guitar",
            component: "ChordDiagram",
            variant: "guitar",
            states: &["open strings", "barre", "higher frets"],
            feature: "chords",
            fixture: "five chords of a guitar",
            seed: 0,
            controls: &[],
            expected: &[(
                "image",
                "A minor: string 6 not played, string 5 open, string 4 fret 2 finger 2, string 3 fret 2 finger 3, string 2 fret 1 finger 1, string 1 open",
            )],
            build: |kit| page(kit, story_diagrams(kit)),
        },
        Story {
            id: "chords.tablature.current",
            component: "TabView",
            variant: "current",
            states: &["beat marked", "slurs", "repeat"],
            feature: "chords",
            fixture: "two bars for a guitar",
            seed: 0,
            controls: &[],
            expected: &[("list", "Riff")],
            build: |kit| page(kit, story_tab(kit)),
        },
        Story {
            id: "chords.song.sheet",
            component: "SongView",
            variant: "sheet",
            states: &["fingerings", "chorus", "chord grid"],
            feature: "chords",
            fixture: "a folk song",
            seed: 0,
            controls: &["lower", "higher", "fingerings"],
            expected: &[("heading", "Shenandoah")],
            build: |kit| page(kit, story_song(kit)),
        },
    ]
}
