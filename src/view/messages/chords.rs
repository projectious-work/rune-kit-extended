//! `ChordMessages`: the texts of chords, tablature and songs, and how a voice says them.

use super::fill;
use super::set::message_set;
use crate::model::chords::{
    Chord, ChordError, ChordPart, Fingering, Hint, HintKind, Naming, Note, SectionKind, Stop,
    TabNote, Touch,
};

message_set! {
    /// The texts of the feature `chords`, in English by default. A host replaces them with
    /// `Kit::with_ext`.
    ChordMessages {
        /// A raised note, for a voice; knows `{note}`.
        sharp_note: "{note} sharp",
        /// A lowered note; knows `{note}`.
        flat_note: "{note} flat",
        /// A lowered note whose letter is a vowel; knows `{note}`.
        flat_vowel: "{note} flat",
        /// What is said behind the root of a chord with nothing else in its name.
        plain: "major",
        /// A minor chord.
        minor: "minor",
        /// Before the number of a major seventh.
        major: "major",
        /// A diminished chord.
        diminished: "diminished",
        /// A half-diminished chord.
        half_diminished: "half-diminished",
        /// An augmented chord.
        augmented: "augmented",
        /// Another step instead of the third; knows `{step}`.
        suspended: "suspended {step}",
        /// A step that is added; knows `{step}`.
        added: "added {step}",
        /// A raised step; knows `{step}`.
        sharp_step: "sharp {step}",
        /// A lowered step; knows `{step}`.
        flat_step: "flat {step}",
        /// Fifth and ninth raised and lowered.
        altered: "altered",
        /// A step that is left out; knows `{step}`.
        without: "without {step}",
        /// The lowest note of a chord; knows `{note}`.
        over_note: "over {note}",
        /// The name of a picture of fingers without a chord.
        fingering: "Fingering",
        /// A string that is not played; knows `{string}`.
        string_muted: "string {string} not played",
        /// An open string; knows `{string}`.
        string_open: "string {string} open",
        /// A string that is pressed; knows `{string}` and `{fret}`.
        string_fret: "string {string} fret {fret}",
        /// The finger that presses it; knows `{finger}`.
        finger: "finger {finger}",
        /// The thumb.
        thumb: "thumb",
        /// A finger across several strings; knows `{fret}`, `{first}` and `{last}`.
        barre: "barre at fret {fret} from string {first} to {last}",
        /// The name of a tablature without a title.
        tab: "Tablature",
        /// A bar of a tablature; knows `{number}`.
        bar: "Bar {number}",
        /// A beat without notes.
        rest: "rest",
        /// A string that is struck and does not sound; knows `{string}`.
        dead: "string {string} dead",
        /// A finger hammers on the next note.
        hammer: "hammer-on",
        /// A finger pulls off to the next note.
        pull: "pull-off",
        /// It slides to higher notes.
        slide_up: "slide up",
        /// It slides to lower notes.
        slide_down: "slide down",
        /// It slides into the note.
        slide_in: "slide in",
        /// The string is bent; knows `{amount}` in whole tones.
        bend: "bend by {amount} tone",
        /// The bent string comes back.
        release: "release",
        /// The note trembles.
        vibrato: "vibrato",
        /// Only the overtone sounds.
        harmonic: "harmonic",
        /// The other hand taps it.
        tap: "tapped",
        /// It is hardly heard.
        ghost: "ghost note",
        /// A part that is played again begins.
        repeat_begins: "repeat from here",
        /// It ends.
        repeat_ends: "repeat ends",
        /// What is said for the beat that sounds now.
        current: "now",
        /// The name of a song without a title.
        song: "Song",
        /// A verse without a name.
        verse: "Verse",
        /// A chorus without a name.
        chorus: "Chorus",
        /// A bridge without a name.
        bridge: "Bridge",
        /// Chords by their bars without a name.
        grid: "Chord grid",
        /// Lines without a name.
        lines: "Lines",
        /// The key; knows `{key}`.
        key: "Key {key}",
        /// The capo; knows `{fret}`.
        capo: "Capo {fret}",
        /// The speed; knows `{beats}`.
        tempo: "{beats} beats per minute",
        /// Who wrote the music; knows `{name}`.
        music: "Music: {name}",
        /// Who wrote the words; knows `{name}`.
        words: "Words: {name}",
        /// Who arranged it; knows `{name}`.
        arranged: "Arranged by {name}",
        /// The name of the buttons of a song.
        toolbar: "Song tools",
        /// The button that moves the chords down.
        lower: "Half step lower",
        /// The button that moves them up.
        higher: "Half step higher",
        /// How far the chords moved; knows `{steps}`.
        moved: "Moved by {steps} half steps",
        /// The button that shows how the fingers stand.
        fingers: "Show fingerings",
        /// The name of the list of them.
        fingerings: "Fingerings",
        /// Said below tablature when the chords moved.
        tab_stays: "The tablature did not move with the chords.",
        /// The title of the column with the sections.
        column_section: "Section",
        /// The title of the column with the chords.
        column_chords: "Chords",
        /// The title of the column with the words.
        column_words: "Words",
        /// The title of the column with the numbers of bars.
        column_bar: "Bar",
        /// The title of the column with the numbers of beats.
        column_beat: "Beat",
        /// The title of the column with the strings.
        column_string: "String",
        /// The title of the column with the frets.
        column_fret: "Fret",
        /// The title of the column with how a note is played.
        column_touch: "Played",
        /// Before a hint; knows `{line}` and `{hint}`.
        hint_on_line: "Line {line}: {hint}",
        /// A directive that is not known; knows `{name}`.
        hint_directive: "The directive {name} is not known and was left out.",
        /// A chord that is not known; knows `{name}`.
        hint_chord: "{name} is no chord that is known here. It does not move with the others.",
        /// A section without an end.
        hint_open: "This section has no end.",
        /// Fingers that cannot be read; knows `{name}`.
        hint_fingering: "The fingers of {name} cannot be read.",
        /// There is nothing.
        empty: "There is nothing to show yet.",
        /// The text is too long.
        too_long: "The text is too long.",
        /// It is no chord.
        no_chord: "This is no chord that is known here.",
        /// It is no fingering.
        no_fingering: "Each string needs a fret, 0 or x, and the frets have to lie within one hand.",
        /// It is no tuning.
        no_tuning: "These are no notes of strings.",
        /// Another number of strings; knows `{line}`.
        uneven: "Line {line}: the number of strings differs from the lines before.",
        /// A sign that is not known; knows `{line}` and `{sign}`.
        unknown_sign: "Line {line}: the sign {sign} is not known in tablature.",
        /// A string or fret that is not there.
        no_place: "There is no such string or fret.",
    }
}

impl ChordMessages {
    /// What a voice says for a note.
    pub fn say_note(&self, note: Note, naming: Naming) -> String {
        let name = note.name(naming);
        let letter = name.trim_end_matches(['♯', '♭']);
        let raised = name.chars().filter(|c| *c == '♯').count();
        let lowered = name.chars().filter(|c| *c == '♭').count();
        let mut said = letter.to_owned();
        for _ in 0..raised {
            said = fill(&self.sharp_note, &[("note", &said)]);
        }
        for _ in 0..lowered {
            let vowel = matches!(said.as_str(), "A" | "E");
            let words = if vowel {
                &self.flat_vowel
            } else {
                &self.flat_note
            };
            said = fill(words, &[("note", &said)]);
        }
        said
    }

    /// What a voice says for a chord.
    pub fn say(&self, chord: &Chord, naming: Naming) -> String {
        let mut said = vec![self.say_note(chord.root(), naming)];
        if chord.parts().is_empty() {
            said.push(self.plain.clone());
        }
        let step = |words: &str, n: u8| fill(words, &[("step", &n.to_string())]);
        for part in chord.parts() {
            said.push(match *part {
                ChordPart::Minor => self.minor.clone(),
                ChordPart::Major => self.major.clone(),
                ChordPart::Diminished => self.diminished.clone(),
                ChordPart::HalfDiminished => self.half_diminished.clone(),
                ChordPart::Augmented => self.augmented.clone(),
                ChordPart::Suspended(n) => step(&self.suspended, n),
                ChordPart::Added(n) => step(&self.added, n),
                ChordPart::Number(n) => n.to_string(),
                ChordPart::Sharp(n) => step(&self.sharp_step, n),
                ChordPart::Flat(n) => step(&self.flat_step, n),
                ChordPart::Altered => self.altered.clone(),
                ChordPart::Without(n) => step(&self.without, n),
            });
        }
        if let Some(bass) = chord.bass() {
            let note = self.say_note(bass, naming);
            said.push(fill(&self.over_note, &[("note", &note)]));
        }
        said.join(" ")
    }

    /// What a voice says for fingers on strings, which count from the highest one as players do.
    pub fn say_fingers(&self, fingering: &Fingering) -> String {
        let count = fingering.stops().len();
        let name = |at: usize| (count - at).to_string();
        let mut said = Vec::new();
        for barre in fingering.barres() {
            let [first, last] = barre.strings.map(name);
            let fret = barre.fret.to_string();
            let places = [("fret", fret.as_str()), ("first", &first), ("last", &last)];
            said.push(fill(&self.barre, &places));
        }
        for (at, stop) in fingering.stops().iter().enumerate() {
            let string = name(at);
            let own = match stop {
                Stop::Muted => fill(&self.string_muted, &[("string", &string)]),
                Stop::Open => fill(&self.string_open, &[("string", &string)]),
                Stop::Fret(fret) => {
                    let fret = fret.to_string();
                    fill(&self.string_fret, &[("string", &string), ("fret", &fret)])
                }
            };
            let finger = fingering.finger(at).map(|finger| match finger {
                'T' => self.thumb.clone(),
                finger => fill(&self.finger, &[("finger", &finger.to_string())]),
            });
            let finger = finger.filter(|_| matches!(stop, Stop::Fret(_)));
            said.push(finger.map_or(own.clone(), |finger| format!("{own} {finger}")));
        }
        said.join(", ")
    }

    /// What is said for how a note is played.
    pub fn touch(&self, touch: Touch) -> String {
        let words = match touch {
            Touch::Hammer => &self.hammer,
            Touch::Pull => &self.pull,
            Touch::Slide { up: true } => &self.slide_up,
            Touch::Slide { up: false } => &self.slide_down,
            Touch::SlideIn { .. } => &self.slide_in,
            Touch::Bend(quarters) => {
                let (whole, rest) = (quarters / 4, usize::from(quarters % 4));
                let rest = ["", "¼", "½", "¾"][rest];
                let whole = if whole == 0 {
                    String::new()
                } else {
                    whole.to_string()
                };
                return fill(&self.bend, &[("amount", &format!("{whole}{rest}"))]);
            }
            Touch::Release => &self.release,
            Touch::Vibrato => &self.vibrato,
            Touch::Harmonic => &self.harmonic,
            Touch::Tap => &self.tap,
            Touch::Ghost => &self.ghost,
        };
        words.clone()
    }

    /// What a voice says for a note of a tablature.
    pub fn say_tab_note(&self, note: &TabNote) -> String {
        let string = note.string().to_string();
        let own = match note.fret() {
            None => fill(&self.dead, &[("string", &string)]),
            Some(0) => fill(&self.string_open, &[("string", &string)]),
            Some(fret) => {
                let fret = fret.to_string();
                fill(&self.string_fret, &[("string", &string), ("fret", &fret)])
            }
        };
        let touches = note.touches().iter().map(|touch| self.touch(*touch));
        std::iter::once(own)
            .chain(touches)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The name of a section whose author gave it none. `None` where no name has to be seen.
    pub fn section(&self, kind: &SectionKind) -> Option<String> {
        Some(match kind {
            SectionKind::Chorus | SectionKind::Recall => self.chorus.clone(),
            SectionKind::Bridge => self.bridge.clone(),
            SectionKind::Other(name) => name.clone(),
            _ => return None,
        })
    }

    /// Why a text cannot be read, for the user who writes it.
    pub fn fault(&self, error: &ChordError) -> String {
        match error {
            ChordError::Empty => self.empty.clone(),
            ChordError::TooLong => self.too_long.clone(),
            ChordError::NoChord => self.no_chord.clone(),
            ChordError::NoFingering => self.no_fingering.clone(),
            ChordError::NoTuning => self.no_tuning.clone(),
            ChordError::Uneven(line) => fill(&self.uneven, &[("line", &line.to_string())]),
            ChordError::UnknownSign { line, sign } => {
                let (line, sign) = (line.to_string(), sign.to_string());
                fill(&self.unknown_sign, &[("line", &line), ("sign", &sign)])
            }
            ChordError::NoPlace => self.no_place.clone(),
        }
    }

    /// What the reader of a song noticed, for its author.
    pub fn hint(&self, hint: &Hint) -> String {
        let named = |words: &str, name: &str| fill(words, &[("name", name)]);
        let words = match &hint.kind {
            HintKind::Directive(name) => named(&self.hint_directive, name),
            HintKind::Chord(name) => named(&self.hint_chord, name),
            HintKind::NotClosed => self.hint_open.clone(),
            HintKind::Fingering(name) => named(&self.hint_fingering, name),
            HintKind::Tab(error @ (ChordError::Uneven(_) | ChordError::UnknownSign { .. })) => {
                return self.fault(error);
            }
            HintKind::Tab(error) => self.fault(error),
        };
        let line = hint.line.to_string();
        fill(&self.hint_on_line, &[("line", &line), ("hint", &words)])
    }
}
