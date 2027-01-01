//! What helps to write songs, tablature and lists of chords (`notation-source`).

use super::source::begins;
use super::{Chord, ChordError, Naming, Note, SectionKind, Song, Tab};
use crate::model::base::aid::{Aid, Entry, Say, at_place, hints, whole_line};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

const DIRECTIVES: [Entry; 16] = [
    ("{title: …}", "the title", "{title: ‸}"),
    ("{subtitle: …}", "a second title", "{subtitle: ‸}"),
    ("{artist: …}", "who plays it", "{artist: ‸}"),
    ("{composer: …}", "who wrote the music", "{composer: ‸}"),
    ("{key: …}", "the key", "{key: ‸}"),
    ("{capo: …}", "the fret on which the capo sits", "{capo: ‸}"),
    ("{time: …}", "the time, such as 3/4", "{time: ‸}"),
    ("{tempo: …}", "the beats in a minute", "{tempo: ‸}"),
    ("{comment: …}", "a remark for who plays", "{comment: ‸}"),
    (
        "{start_of_verse}",
        "a verse",
        "{start_of_verse}\n‸\n{end_of_verse}\n",
    ),
    (
        "{start_of_chorus}",
        "a chorus",
        "{start_of_chorus}\n‸\n{end_of_chorus}\n",
    ),
    ("{chorus}", "plays the chorus again", "{chorus}"),
    (
        "{start_of_bridge}",
        "a bridge",
        "{start_of_bridge}\n‸\n{end_of_bridge}\n",
    ),
    (
        "{start_of_tab}",
        "lines of strings",
        "{start_of_tab}\ne|--‸--|\nB|----|\nG|----|\nD|----|\nA|----|\nE|----|\n{end_of_tab}\n",
    ),
    (
        "{start_of_grid}",
        "chords by their bars",
        "{start_of_grid}\n| ‸ . . . |\n{end_of_grid}\n",
    ),
    (
        "{define: …}",
        "how a hand plays a chord",
        "{define: ‸ base-fret 1 frets x 0 2 2 1 0}",
    ),
];
const TAB: [Entry; 10] = [
    ("-", "the string goes on", "-"),
    ("0", "the string without a finger", "0"),
    ("x", "a string that is stopped", "x"),
    ("h", "a finger strikes the string", "h"),
    ("p", "a finger pulls the string", "p"),
    ("/", "slides upward", "/"),
    ("\\", "slides downward", "\\"),
    ("b", "bends the string", "b"),
    ("~", "the note swings", "~"),
    ("|", "the end of a bar", "|"),
];
const PARTS: [(&str, &str); 12] = [
    ("m", "minor"),
    ("7", "with a small seventh"),
    ("maj7", "with a large seventh"),
    ("m7", "minor with a small seventh"),
    ("sus4", "the fourth step instead of the third"),
    ("sus2", "the second step instead of the third"),
    ("6", "with the sixth step"),
    ("9", "with the ninth step"),
    ("add9", "with the ninth step and no seventh"),
    ("dim", "diminished"),
    ("aug", "augmented"),
    ("5", "without the third"),
];

/// The chords that belong to a key, the first one first.
fn of_key(key: &Chord) -> Vec<Chord> {
    let (steps, minor): ([i32; 6], [bool; 6]) = if key.is_minor() {
        ([0, 3, 5, 7, 8, 10], [true, false, true, true, false, false])
    } else {
        ([0, 5, 7, 9, 2, 4], [false, false, false, true, true, true])
    };
    let letters = if key.is_minor() {
        [0, 2, 3, 4, 5, 6]
    } else {
        [0, 3, 4, 5, 1, 2]
    };
    let root = key.root();
    let first = "CDEFGAB"
        .chars()
        .cycle()
        .skip_while(move |c| *c != root.letter());
    let names: Vec<char> = first.take(7).collect();
    let chord = |at: usize| {
        let plain = Note::new(names[letters[at]], 0)?;
        let place = i32::from(root.place()) + steps[at];
        let raised = (place - i32::from(plain.place()) + 6).rem_euclid(12) - 6;
        let note = Note::new(plain.letter(), i8::try_from(raised).ok()?)?;
        let name = note.name(Naming::English) + if minor[at] { "m" } else { "" };
        Chord::parse(&name, Naming::English).ok()
    };
    (0..6).filter_map(chord).collect()
}

/// Offers names of chords in place of the letters that are typed.
fn chords(aid: &mut Aid<'_>, typed: &std::ops::Range<usize>, near: &[Chord], naming: Naming) {
    let word = aid.before[typed.clone()].to_owned();
    if let Ok(chord) = Chord::parse(&word, naming)
        && chord.parts().is_empty()
        && chord.bass().is_none()
    {
        for (part, means) in PARTS {
            let name = format!("{word}{part}");
            aid.add(typed, &name, means, &name);
        }
        return;
    }
    let mut seen: Vec<String> = Vec::new();
    for chord in near {
        let name = chord.name(naming).replace('♯', "#").replace('♭', "b");
        if !seen.contains(&name) && name != word {
            aid.add(typed, &name, "", &name);
            seen.push(name);
        }
    }
}

impl Song {
    /// What can stand at the byte `caret` of a text in the notation of `ChordPro`, which may have
    /// mistakes: directives, the chords of the song and of its key, and the signs of the strings. `say`
    /// gives the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, naming: Naming, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let line = aid.line();
        let here = aid.here();
        let start = line.trim_start();
        let song = Song::parse(text, naming).ok();
        let key = song.as_ref().and_then(Song::key);
        if let Some(inner) = start.strip_prefix('{').filter(|inner| !inner.contains('}')) {
            let from = caret - start.len();
            let Some((name, value)) = inner.split_once([':', ' ']) else {
                aid.all(&(from..caret), &DIRECTIVES);
                return aid.done();
            };
            let typed = caret - value.trim_start().len()..caret;
            let values: &[&str] = match name {
                "key" => &["C", "G", "D", "A", "E", "F", "Bb", "Am", "Em", "Dm"],
                "time" => &["4/4", "3/4", "6/8", "2/4"],
                "capo" => &["1", "2", "3", "4", "5", "7"],
                _ => &[],
            };
            for value in values {
                aid.add(&typed, value, "", &format!("{value}}}"));
            }
            return aid.done();
        }
        // The last directive says in which section the caret stands.
        let inside = aid.before.rsplit('{').find_map(|part| {
            let name = part.split(['}', ':', ' ']).next()?;
            let closes = name.starts_with("end_of_") || matches!(name, "eot" | "eov" | "eoc");
            if closes {
                Some(None)
            } else {
                begins(name).map(Some)
            }
        });
        if inside.flatten() == Some(SectionKind::Tab) && !start.is_empty() {
            aid.all(&here, &TAB);
            return aid.done();
        }
        if let Some((_, name)) = line
            .rsplit_once('[')
            .filter(|(_, name)| !name.contains(']'))
        {
            let mut near = key.map(of_key).unwrap_or_default();
            near.extend(song.iter().flat_map(|song| song.chords()).cloned());
            if near.is_empty() {
                near = Chord::parse("C", naming).iter().flat_map(of_key).collect();
            }
            chords(&mut aid, &(caret - name.len()..caret), &near, naming);
            return aid.done();
        }
        if start.is_empty() {
            aid.all(&here, &DIRECTIVES);
        }
        aid.add(&here, "[…]", "a chord over the next syllable", "[‸]");
        aid.done()
    }

    /// How a song is written, for the help beside it.
    pub fn writing_hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 8] = [
            ("[C]Oh, [G7]when", "a chord over the syllable behind it"),
            (
                "{title: Name}",
                "the title; also artist, composer and others",
            ),
            ("{key: G}", "the key"),
            ("{capo: 2}", "the fret on which the capo sits"),
            (
                "{start_of_chorus} … {end_of_chorus}",
                "a chorus; also verse and bridge",
            ),
            ("{chorus}", "plays the chorus again"),
            ("{comment: Slowly}", "a remark for who plays"),
            ("{start_of_tab} … {end_of_tab}", "lines of strings"),
        ];
        hints(&LINES, say)
    }
}

impl Tab {
    /// What can stand at the byte `caret` of a tablature, as [`Song::suggest`] says it for songs.
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let here = aid.here();
        if aid.line().trim().is_empty() {
            const LINES: [Entry; 2] = [
                (
                    "e|----|",
                    "six strings of a guitar",
                    "e|--‸--|\nB|----|\nG|----|\nD|----|\nA|----|\nE|----|\n",
                ),
                (
                    "G|----|",
                    "four strings of a bass",
                    "G|--‸--|\nD|----|\nA|----|\nE|----|\n",
                ),
            ];
            aid.all(&here, &LINES);
        } else {
            aid.all(&here, &TAB);
        }
        aid.done()
    }

    /// How a tablature is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 7] = [
            (
                "e|--0--3--|",
                "a string with its frets; the highest one stands on top",
            ),
            (
                "|",
                "the end of a bar; it stands in all lines at the same place",
            ),
            ("5h7", "a finger strikes the string"),
            ("7p5", "a finger pulls the string"),
            ("5/7", "slides upward; \\ slides downward"),
            ("7b9", "bends the string"),
            ("x", "a string that is stopped"),
        ];
        hints(&LINES, say)
    }
}

impl Chord {
    /// What can stand at the byte `caret` of a list of names of chords with spaces or lines between
    /// them, as [`Song::suggest`] says it for songs.
    pub fn suggest(text: &str, caret: usize, naming: Naming, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let typed = aid.word(|c| !c.is_whitespace() && c != ',');
        let near: Vec<Chord> = Chord::parse("C", naming).iter().flat_map(of_key).collect();
        chords(&mut aid, &typed, &near, naming);
        aid.done()
    }

    /// How the name of a chord is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 7] = [
            ("C", "a major chord"),
            ("Am", "minor"),
            ("F#, Bb", "half a step higher or lower"),
            ("G7, Cmaj7", "with a small and with a large seventh"),
            ("Dsus4", "the fourth step instead of the third"),
            ("Bdim, Caug", "diminished and augmented"),
            ("D/F#", "with another note in the bass"),
        ];
        hints(&LINES, say)
    }
}

impl ChordError {
    /// The bytes of `text` that the error is about, for a
    /// [`SourceMistake`] with the words of
    /// [`ChordMessages::fault`](crate::view::messages::ChordMessages::fault).
    pub fn mistake(&self, text: &str, words: impl Into<String>) -> SourceMistake {
        match self {
            ChordError::Uneven(line) => SourceMistake::new(whole_line(text, *line), words),
            ChordError::UnknownSign { line, sign } => {
                let whole = whole_line(text, *line);
                let column = text[whole.clone()].chars().position(|c| c == *sign);
                let before = text[..whole.start].rsplit('\n').next().unwrap_or_default();
                let at = column.map(|at| at + before.chars().count() + 1);
                let mut at = at.map_or(whole, |column| at_place(text, *line, column));
                at.end = at.end.min(at.start + sign.len_utf8());
                SourceMistake::new(at, words)
            }
            _ => SourceMistake::anywhere(words),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(all: Vec<SourceOption>) -> Vec<String> {
        all.into_iter().map(|o| o.label).collect()
    }

    #[test]
    fn the_chords_of_the_key_are_offered() {
        let say = |text: &str| text.to_owned();
        let at = |text: &str| labels(Song::suggest(text, text.len(), Naming::English, &say));
        assert_eq!(at("{key: E}\nOh ["), ["E", "A", "B", "C#m", "F#m", "G#m"]);
        assert_eq!(at("{key: Dm}\nOh ["), ["Dm", "F", "Gm", "Am", "Bb", "C"]);
        assert_eq!(at("Oh [G")[..2], ["Gm", "G7"]);
        assert_eq!(at("{time: ")[0], "4/4");
        assert!(at("{sta").contains(&"{start_of_tab}".to_owned()));
        assert_eq!(at("{sot}\ne|--")[1], "0");
        assert_eq!(at("{sot}\ne|--|\n{eot}\nOh "), ["[…]"]);
    }

    #[test]
    fn everything_that_is_offered_can_be_read() {
        for (label, _, insert) in DIRECTIVES {
            let text = format!("{}\nOh [C]yes", insert.replace('‸', "C"));
            let text = text.replace("--C--", "--5--");
            let song = Song::parse(&text, Naming::English).unwrap();
            assert!(song.hints().is_empty(), "{label}: {:?}", song.hints());
        }
        for (part, _) in PARTS {
            assert!(
                Chord::parse(&format!("C{part}"), Naming::English).is_ok(),
                "{part}"
            );
        }
    }

    #[test]
    fn a_mistake_has_its_place() {
        let text = "\ne|--5--|\nB|--§--|";
        let mistake = Tab::parse(text).unwrap_err().mistake(text, "?");
        assert_eq!(&text[mistake.at.unwrap()], "§");
    }
}
