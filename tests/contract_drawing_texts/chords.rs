//! `chords@v1`: chords, fingerings, tablature and songs.

use rune_kit_extended::model::chords::{
    Beat, Chord, ChordError, ChordMark, Detail, Fingering, GridCell, HintKind, MOST_BYTES,
    MOST_CHORDS, MOST_FRET, MOST_LINES, MOST_NOTES, MOST_STRINGS, Naming, Note, SectionKind, Song,
    SongLine, Stop, Tab, TabNote, Touch, Tuning,
};

pub fn chord(text: &str) -> Chord {
    Chord::parse(text, Naming::English).unwrap_or_else(|e| panic!("{e:?} in {text}"))
}

pub fn fingering(text: &str) -> Fingering {
    Fingering::parse(text).unwrap_or_else(|e| panic!("{e:?} in {text}"))
}

pub fn tab(text: &str) -> Tab {
    Tab::parse(text).unwrap_or_else(|e| panic!("{e:?} in {text}"))
}

pub fn song(text: &str) -> Song {
    Song::parse(text, Naming::English)
        .unwrap_or_else(|e| panic!("{e:?} in {}", &text[..text.len().min(300)]))
}

/// Six strings; `line` is the highest, and the others only sound on.
pub fn on_first(line: &str) -> String {
    let rest = "-".repeat(line.len());
    let mut text = format!("e|{line}|\n");
    for name in ["B", "G", "D", "A", "E"] {
        text.push_str(&format!("{name}|{rest}|\n"));
    }
    text
}

fn steps(tones: &[u32]) -> u16 {
    tones.iter().map(|tone| 1_u16 << (tone % 12)).sum()
}

// --- Chords ---

/// `CRD-001`, J1.1: a chord holds the notes that its name means.
#[test]
fn crd001_a_chord_holds_its_notes() {
    // Half steps from C, by the usual theory of chords.
    for (name, tones) in [
        ("C", &[0, 4, 7][..]),
        ("Cm", &[0, 3, 7]),
        ("C7", &[0, 4, 7, 10]),
        ("Cmaj7", &[0, 4, 7, 11]),
        ("Cm7", &[0, 3, 7, 10]),
        ("C6", &[0, 4, 7, 9]),
        ("C9", &[0, 2, 4, 7, 10]),
        ("Cadd9", &[0, 2, 4, 7]),
        ("Csus4", &[0, 5, 7]),
        ("Csus2", &[0, 2, 7]),
        ("C5", &[0, 7]),
        ("Cdim", &[0, 3, 6]),
        ("Cdim7", &[0, 3, 6, 9]),
        ("Cm7b5", &[0, 3, 6, 10]),
        ("Caug", &[0, 4, 8]),
        ("C7b9", &[0, 1, 4, 7, 10]),
        ("C7#9", &[0, 3, 4, 7, 10]),
        ("F#m", &[6, 9, 13]),
        ("Bb", &[10, 14, 17]),
        ("G/B", &[7, 11, 14]),
        ("C/D", &[0, 2, 4, 7]),
    ] {
        let read = chord(name);
        let held = read.tones() | read.bass().map_or(0, |bass| 1 << bass.place());
        assert_eq!(held, steps(tones), "{name}: {held:012b}");
        for tone in tones.iter().filter(|_| read.bass().is_none()) {
            let note = (b'A'..=b'G').find_map(|letter| {
                [-1, 0, 1].into_iter().find_map(|raised| {
                    Note::new(letter as char, raised)
                        .filter(|note| u32::from(note.place()) % 12 == tone % 12)
                })
            });
            assert!(read.holds(note.unwrap()), "{name} holds {tone}");
        }
    }
    // A step that is left out is written with or without brackets.
    let without = ["C7no5", "C7(no5)"]
        .into_iter()
        .find_map(|name| Chord::parse(name, Naming::English).ok());
    assert_eq!(
        without.expect("a step can be left out").tones(),
        steps(&[0, 4, 10])
    );
    assert!(chord("Am").is_minor() && !chord("A").is_minor() && !chord("Amaj7").is_minor());
    assert_eq!(
        chord("F#/A#").bass().map(|n| (n.letter(), n.raised())),
        Some(('A', 1))
    );
}

/// `CRD-001`: what is no chord is refused.
#[test]
fn crd001_other_text_is_no_chord() {
    for text in [
        "",
        " ",
        "H",
        "Xm",
        "Cxyz",
        "hello",
        "7",
        "C/",
        "C/X",
        "C##############",
        "C\u{202E}",
    ] {
        assert!(Chord::parse(text, Naming::English).is_err(), "{text:?}");
    }
    assert!(matches!(
        Chord::parse("", Naming::English),
        Err(ChordError::Empty | ChordError::NoChord)
    ));
    assert!(Chord::parse(&"C".repeat(100_000), Naming::English).is_err());
}

/// `CRD-002`, J1.1: a chord has one name, whichever of the usual ways it was read from.
#[test]
fn crd002_a_chord_has_one_name() {
    for ways in [
        &["Cmaj7", "CM7"][..],
        &["Cm", "Cmin", "C-"],
        &["Cm7", "Cmin7", "C-7"],
        &["Cdim", "C°"],
        &["Caug", "C+"],
        &["Cm7b5", "Cø"],
    ] {
        let first = chord(ways[0]);
        for way in ways {
            match Chord::parse(way, Naming::English) {
                Ok(read) => assert_eq!(
                    (read.name(Naming::English), read.tones()),
                    (first.name(Naming::English), first.tones()),
                    "{way}"
                ),
                Err(error) => panic!("{way}: {error:?}"),
            }
        }
    }
    for root in [
        "C", "C#", "Db", "D", "Eb", "E", "F", "F#", "Gb", "G", "Ab", "A", "Bb", "B",
    ] {
        for quality in [
            "", "m", "7", "maj7", "m7", "6", "m6", "9", "add9", "sus4", "sus2", "dim", "aug",
            "m7b5", "7b9", "13", "/E",
        ] {
            let read = chord(&format!("{root}{quality}"));
            for naming in [Naming::English, Naming::German] {
                assert_eq!(
                    Chord::parse(&read.name(naming), naming).as_ref(),
                    Ok(&read),
                    "{}",
                    read.name(naming)
                );
            }
        }
    }
}

/// `CRD-003`, `[chord]`, J4.1: in German H is the note below C and B the one below H; reading and writing are separate.
#[test]
fn crd003_notes_have_english_or_german_names() {
    let german = |text: &str| Chord::parse(text, Naming::German).unwrap();
    assert_eq!(german("H"), chord("B"));
    assert_eq!(german("B"), chord("Bb"));
    assert_eq!(
        german("Hm7").name(Naming::English),
        chord("Bm7").name(Naming::English)
    );
    assert!(
        chord("B").name(Naming::German).starts_with('H')
            && chord("Bb").name(Naming::German).starts_with('B')
    );
    assert_eq!(chord("G/B").name(Naming::German), "G/H");
    assert_eq!(Naming::default(), Naming::English);
    let read = Song::parse("[H]Wort [B]Wort", Naming::German).unwrap();
    assert_eq!(read.chords(), [&chord("B"), &chord("Bb")]);
}

/// `CRD-004`: root and bass move by the same number of half steps, and the quality stays.
#[test]
fn crd004_a_chord_is_moved() {
    for name in ["C", "F#m7", "Bb/D", "G7b9", "Am/E", "Ebsus4"] {
        let read = chord(name);
        for by in [-13, -12, -1, 0, 1, 2, 7, 11, 12, 25] {
            let moved = read.transposed(by);
            let place = |note: Note| (i32::from(note.place()) + by).rem_euclid(12);
            assert_eq!(
                i32::from(moved.root().place()),
                place(read.root()),
                "{name} by {by}"
            );
            assert_eq!(
                moved.bass().map(|n| i32::from(n.place())),
                read.bass().map(place)
            );
            assert_eq!(moved.parts(), read.parts());
        }
    }
}

// --- Fingerings ---

/// `CRD-010`, J1.2: a fingering is made from stops or from text, and a finger over several strings is a barre.
#[test]
fn crd010_fingerings_are_read_with_their_barres() {
    let c = fingering("x32010");
    let stops = [
        Stop::Muted,
        Stop::Fret(3),
        Stop::Fret(2),
        Stop::Open,
        Stop::Fret(1),
        Stop::Open,
    ];
    assert_eq!(c.stops(), stops);
    assert_eq!(Fingering::new(&stops), Ok(c.clone()));
    assert_eq!(
        (c.frets(), fingering("000000").frets()),
        (Some([1, 3]), None)
    );
    assert!(c.barres().is_empty());
    let c = c.fingers("-32-1-");
    assert_eq!(
        (0..6).map(|n| c.finger(n)).collect::<Vec<_>>(),
        [None, Some('3'), Some('2'), None, Some('1'), None]
    );
    assert!(c.barres().is_empty());
    let f = fingering("133211").fingers("134211").barres();
    assert_eq!((f.len(), f[0].fret), (1, 1));
    // From the lowest to the highest of six strings; whether the end is named or the one behind it is open.
    assert!(
        (5..=6).contains(&f[0].strings[1].abs_diff(f[0].strings[0])),
        "{f:?}"
    );
    let a = fingering("x02220").fingers("--111-").barres();
    assert!(
        a.len() == 1 && a[0].fret == 2 && a[0].strings[0].abs_diff(a[0].strings[1]) < 5,
        "{a:?}"
    );
    for text in ["", "hello", "x3?010"] {
        assert!(Fingering::parse(text).is_err(), "{text}");
    }
}

const QUALITIES: [&str; 20] = [
    "", "m", "7", "maj7", "m7", "6", "m6", "9", "m9", "maj9", "add9", "sus2", "sus4", "7sus4", "5",
    "dim", "dim7", "m7b5", "aug", "7b9",
];

/// `CRD-011`, `CRD-012`, quality (correctness), J1.2: a known fingering sounds only notes of its chord, and lacks none but the fifth.
#[test]
fn crd011_known_fingerings_sound_their_chord() {
    let mut known = 0;
    for tuning in [
        Tuning::guitar(),
        Tuning::bass(),
        Tuning::ukulele(),
        Tuning::mandolin(),
        Tuning::new(&["D2", "A2", "D3", "G3", "B3", "E4"]).unwrap(),
    ] {
        for root in [
            "C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
        ] {
            for quality in QUALITIES.into_iter().chain(["/G", "m/C", "7/D"]) {
                let wanted = chord(&format!("{root}{quality}"));
                let Some(found) = Fingering::known(&wanted, &tuning) else {
                    continue;
                };
                known += 1;
                let sound = tuning
                    .sounding(&found)
                    .into_iter()
                    .flatten()
                    .fold(0_u16, |all, note| all | 1 << (note % 12));
                let bass = wanted.bass().map_or(0, |note| 1 << note.place());
                assert_eq!(
                    sound & !(wanted.tones() | bass),
                    0,
                    "{root}{quality}: {found:?}"
                );
                let fifth = [6, 7, 8].map(|step| 1_u16 << ((wanted.root().place() + step) % 12));
                let missing = wanted.tones() & !sound;
                assert!(
                    missing == 0 || fifth.contains(&missing),
                    "{root}{quality} lacks {missing:012b}: {found:?}"
                );
            }
        }
    }
    assert!(known > 100, "{known}");
    for name in ["C", "G", "D", "A", "E", "Am", "Em", "Dm", "F"] {
        assert!(
            Fingering::known(&chord(name), &Tuning::guitar()).is_some(),
            "{name}"
        );
    }
}

/// `CRD-012`: a tuning names its strings from the lowest, each with its octave.
#[test]
fn crd012_tunings_name_their_strings() {
    for (tuning, names, between) in [
        (
            Tuning::guitar(),
            &["E", "A", "D", "G", "B", "E"][..],
            &[5, 5, 5, 4, 5][..],
        ),
        (Tuning::bass(), &["E", "A", "D", "G"], &[5, 5, 5]),
        (Tuning::ukulele(), &["G", "C", "E", "A"], &[-7, 4, 5]),
        (Tuning::mandolin(), &["G", "D", "A", "E"], &[7, 7, 7]),
    ] {
        assert_eq!(
            tuning
                .notes()
                .map(|n| n.name(Naming::English))
                .collect::<Vec<_>>(),
            names
        );
        assert_eq!(tuning.count(), names.len());
        let open = Fingering::new(&vec![Stop::Open; names.len()]).unwrap();
        let sound: Vec<i32> = tuning
            .sounding(&open)
            .into_iter()
            .map(|note| i32::from(note.unwrap()))
            .collect();
        assert_eq!(
            sound
                .windows(2)
                .map(|two| two[1] - two[0])
                .collect::<Vec<_>>(),
            between
        );
    }
    assert_eq!(
        Tuning::new(&["E2", "A2", "D3", "G3", "B3", "E4"]),
        Ok(Tuning::guitar())
    );
    assert!(
        Tuning::new(&["X2"]).is_err() && Tuning::new(&["E"]).is_err() && Tuning::new(&[]).is_err()
    );
    let sound = Tuning::guitar().sounding(&fingering("x32010"));
    assert!(sound[0].is_none() && sound[1..].iter().all(Option::is_some));
}

// --- Tablature ---

/// `CRD-020`, J2.1: strings with and without names, in several systems, with words above; other lines are remarks.
#[test]
fn crd020_tablature_is_read_from_plain_text() {
    let system = "Am        C\ne|-0---3-|-5-|\nB|-1---5-|---|\nG|-2---5-|---|\nD|-2-----|---|\nA|-0-----|---|\nE|-------|---|\n";
    let read = tab(&format!(
        "Play it slowly\n\n---------------\n\n{system}\n{}",
        on_first("-7-")
    ));
    assert_eq!((read.strings().len(), read.bars()), (6, 3));
    let words: Vec<&str> = read.beats().map(|(_, beat)| beat.words()).collect();
    assert!(
        words[0].contains("Am") && words.iter().any(|w| w.contains('C')),
        "{words:?}"
    );
    assert!(
        read.remarks()
            .iter()
            .any(|line| line.contains("Play it slowly"))
    );
    assert!(
        !read.remarks().iter().any(|line| line.contains("----")),
        "{:?}",
        read.remarks()
    );
    let frets: Vec<Vec<(usize, Option<u8>)>> = read
        .beats()
        .map(|(_, beat)| {
            beat.notes()
                .iter()
                .map(|n| (n.string(), n.fret()))
                .collect()
        })
        .collect();
    // String 1 is the highest line.
    assert_eq!(frets.len(), 4);
    for note in [
        (1, Some(0)),
        (2, Some(1)),
        (3, Some(2)),
        (4, Some(2)),
        (5, Some(0)),
    ] {
        assert!(frets[0].contains(&note), "{note:?} in {:?}", frets[0]);
    }
    assert_eq!(
        (&frets[2][..], &frets[3][..]),
        (&[(1, Some(5))][..], &[(1, Some(7))][..])
    );
    let bare = tab("|-0-2-|\n|-----|\n|-----|\n|-----|\n");
    assert_eq!((bare.strings().len(), bare.beats().count()), (4, 2));
}

/// The ways of playing in a line, in their order.
fn touches(line: &str) -> Vec<Touch> {
    let read = tab(&on_first(line));
    read.beats()
        .flat_map(|(_, beat)| {
            beat.notes()
                .iter()
                .flat_map(|n| n.touches().to_vec())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// `CRD-021`, `[tab_notation]`: each sign is read as a way of playing.
#[test]
fn crd021_signs_are_ways_of_playing() {
    for (line, want) in [
        ("-5h7-", Touch::Hammer),
        ("-7p5-", Touch::Pull),
        ("-5/7-", Touch::Slide { up: true }),
        ("-7\\5-", Touch::Slide { up: false }),
        ("-5s7-", Touch::Slide { up: true }),
        ("-/7--", Touch::SlideIn { up: true }),
        // Two frets are four quarter tones.
        ("-7b9-", Touch::Bend(4)),
        ("-7~--", Touch::Vibrato),
        ("-7v--", Touch::Vibrato),
        ("-<12>-", Touch::Harmonic),
        ("-(5)-", Touch::Ghost),
        ("-t12-", Touch::Tap),
    ] {
        assert_eq!(touches(line), [want], "{line}");
    }
    let bent = touches("-7b9r7-");
    assert!(
        bent.contains(&Touch::Bend(4)) && bent.contains(&Touch::Release),
        "{bent:?}"
    );
    let dead = tab(&on_first("-x-"));
    let (_, beat) = dead.beats().next().unwrap();
    assert_eq!(
        (beat.notes()[0].fret(), beat.notes()[0].string()),
        (None, 1)
    );
    assert_eq!(
        tab(&on_first("-<12>-")).beats().next().unwrap().1.notes()[0].fret(),
        Some(12)
    );
}

/// `CRD-022`: colons beside bar lines mark a part that is played again.
#[test]
fn crd022_colons_are_repeats() {
    let lines = ["e", "B", "G", "D"].map(|name| format!("{name}|:-0-|-1-:|-2-|"));
    let read = tab(&lines.join("\n"));
    let bars: Vec<usize> = read.beats().map(|(bar, _)| bar).collect();
    let mut each = bars.clone();
    each.dedup();
    assert_eq!(
        each.iter()
            .map(|bar| read.repeats(*bar))
            .collect::<Vec<_>>(),
        [[true, false], [false, true], [false, false]]
    );
}

/// `CRD-023`: two digits are one fret, and notes that begin at one place are one beat.
#[test]
fn crd023_two_digits_are_one_fret() {
    let read = tab("e|-12--3-|\nB|-10----|\nG|----9--|\nD|-------|");
    let beats: Vec<Vec<(usize, Option<u8>)>> = read
        .beats()
        .map(|(_, beat)| {
            beat.notes()
                .iter()
                .map(|n| (n.string(), n.fret()))
                .collect()
        })
        .collect();
    assert_eq!(beats.len(), 3);
    assert!(
        beats[0].len() == 2
            && beats[0].contains(&(1, Some(12)))
            && beats[0].contains(&(2, Some(10)))
    );
    assert_eq!(
        (&beats[1][..], &beats[2][..]),
        (&[(3, Some(9))][..], &[(1, Some(3))][..])
    );
}

/// `CRD-024`, J2.1: an unknown sign, another number of strings, and no note are errors with their line.
#[test]
fn crd024_wrong_tablature_is_an_error() {
    let sign = "e|-0-1-|\nB|-?-1-|\nG|-----|\nD|-----|";
    assert_eq!(
        Tab::parse(sign),
        Err(ChordError::UnknownSign { line: 2, sign: '?' })
    );
    let uneven = format!("{}\ne|-1-|\nB|---|\nG|---|\nD|---|\n", on_first("-0-"));
    // The second system begins in line 8 and ends in line 11; which of them is named is open.
    let error = Tab::parse(&uneven).unwrap_err();
    assert!(
        matches!(error, ChordError::Uneven(line) if (8..=12).contains(&line)),
        "{error:?}"
    );
    for text in ["", "\n\n", "only words", &on_first("-----")] {
        assert!(Tab::parse(text).is_err(), "{text:?}");
    }
}

/// `[tab]`: a tablature is also made from bars and beats.
#[test]
fn crd020_tablature_is_made_from_beats() {
    let beat = Beat::new([TabNote::new(1, 3).touch(Touch::Vibrato), TabNote::dead(6)])
        .over("G")
        .length(2.0);
    let made = Tab::new(&Tuning::guitar())
        .bar([beat.clone(), Beat::new([])])
        .unwrap()
        .repeat(true, true);
    assert_eq!((made.bars(), made.beats().count()), (1, 2));
    let (bar, first) = made.beats().next().unwrap();
    assert_eq!((first, made.repeats(bar)), (&beat, [true, true]));
    for note in [
        TabNote::new(7, 1),
        TabNote::new(0, 1),
        TabNote::new(1, MOST_FRET + 1),
    ] {
        assert!(
            Tab::new(&Tuning::guitar())
                .bar([Beat::new([note.clone()])])
                .is_err(),
            "{note:?}"
        );
    }
    assert!(
        Tab::new(&Tuning::guitar())
            .bar([Beat::new([TabNote::new(6, MOST_FRET)])])
            .is_ok()
    );
}

// --- Songs ---

pub const SONG: &str = "{title: The Hill}\n{subtitle: A walk}\n{artist: Nobody}\n{composer: Somebody}\n{copyright: 2026 Nobody}\n\
    {key: G}\n{time: 3/4}\n{tempo: 90}\n{capo: 2}\n{comment: Softly}\n\n\
    {start_of_verse: Verse 1}\n[G]Over the [C]hill I [G]go\n[Em]down to the [D7]sea\n{end_of_verse}\n\n\
    {soc}\n[C]Oh the [D]hill\n{eoc}\n\n\
    {start_of_bridge}\nWords [Am]alone\n{end_of_bridge}\n\n\
    {start_of_tab}\ne|-3-5-|\nB|-----|\nG|-----|\nD|-----|\nA|-----|\nE|-----|\n{end_of_tab}\n\n\
    {start_of_grid}\n| G . . | C . . |\n{end_of_grid}\n{chorus}\n";

/// `CRD-030`, J2.2: details, sections and the chords with the words over which they stand.
#[test]
fn crd030_a_song_is_read() {
    let read = song(SONG);
    assert!(read.hints().is_empty(), "{:?}", read.hints());
    for (detail, text) in [
        (Detail::Title, "The Hill"),
        (Detail::Subtitle, "A walk"),
        (Detail::Artist, "Nobody"),
        (Detail::Composer, "Somebody"),
        (Detail::Copyright, "2026 Nobody"),
        (Detail::Time, "3/4"),
        (Detail::Tempo, "90"),
        (Detail::Capo, "2"),
    ] {
        assert_eq!(read.detail(detail), Some(text), "{detail:?}");
    }
    assert_eq!(
        (read.key(), read.detail(Detail::Album)),
        (Some(&chord("G")), None)
    );
    let of = |kind: &SectionKind| {
        read.sections()
            .iter()
            .find(|s| s.kind == *kind)
            .unwrap_or_else(|| panic!("no {kind:?}"))
    };
    let verse = of(&SectionKind::Verse);
    assert_eq!((verse.label.as_str(), verse.lines.len()), ("Verse 1", 2));
    let SongLine::Lyrics(pieces) = &verse.lines[0] else {
        panic!("{:?}", verse.lines[0])
    };
    let line: Vec<_> = pieces
        .iter()
        .map(|p| (p.over.clone(), p.words.as_str()))
        .collect();
    let over = |name: &str| Some(ChordMark::Chord(chord(name)));
    assert_eq!(
        line,
        [
            (over("G"), "Over the "),
            (over("C"), "hill I "),
            (over("G"), "go")
        ]
    );
    of(&SectionKind::Bridge);
    of(&SectionKind::Recall);
    assert!(of(&SectionKind::Chorus).lines.len() == 1 && read.has_tab());
    assert!(
        of(&SectionKind::Tab)
            .lines
            .iter()
            .any(|line| matches!(line, SongLine::Tab(tab) if tab.beats().count() == 2))
    );
    let grid = of(&SectionKind::Grid)
        .lines
        .iter()
        .find_map(|line| match line {
            SongLine::Grid(cells) => Some(cells),
            _ => None,
        });
    assert!(grid.unwrap().contains(&GridCell::Chord(chord("C"))));
    let comment = |line: &SongLine| matches!(line, SongLine::Comment(text) if text == "Softly");
    assert!(read.sections().iter().flat_map(|s| &s.lines).any(comment));
    let short = song(
        "{t: Short}\n{st: Form}\n{c: Say it}\n{sov}\n[C]a\n{eov}\n{meta: artist Ann}\n{meta: artist Bob}",
    );
    assert_eq!(
        (short.detail(Detail::Title), short.detail(Detail::Subtitle)),
        (Some("Short"), Some("Form"))
    );
    assert_eq!(
        short.all(Detail::Artist).collect::<Vec<_>>(),
        ["Ann", "Bob"]
    );
}

fn chords_of(song: &Song) -> Vec<String> {
    song.chords()
        .into_iter()
        .map(|chord| chord.name(Naming::English))
        .collect()
}

/// `CRD-030`: `transpose` moves the chords that follow, and the key if no chord stands before it.
#[test]
fn crd030_a_directive_moves_what_follows() {
    let before = song("{key: C}\n{transpose: 2}\n[C]a [F]b");
    assert_eq!(before.key(), Some(&chord("D")));
    assert!(
        chords_of(&before)
            .iter()
            .all(|name| ["D", "G"].contains(&name.as_str()))
    );
    let later = song("{key: C}\n[C]a\n{transpose: 2}\n[F]b");
    assert_eq!(later.key(), Some(&chord("C")));
    assert!(
        chords_of(&later).contains(&"C".to_owned()) && chords_of(&later).contains(&"G".to_owned())
    );
    assert!(!chords_of(&later).contains(&"F".to_owned()));
}

/// `CRD-031`, J2.2: a moved song has all chords and the key moved and spelled as the key asks; its tablature stays.
#[test]
fn crd031_a_song_is_moved() {
    let read = song("{key: C}\n[C]a [F]b [G]c [Am]d");
    for (by, key, chords) in [
        (3, "Eb", ["Eb", "Ab", "Bb", "Cm"]),
        (4, "E", ["E", "A", "B", "C#m"]),
        (-3, "A", ["A", "D", "E", "F#m"]),
        (5, "F", ["F", "Bb", "C", "Dm"]),
        (12, "C", ["C", "F", "G", "Am"]),
    ] {
        let moved = read.transposed(by);
        assert_eq!(
            moved.key().map(|k| k.name(Naming::English)).as_deref(),
            Some(key)
        );
        assert_eq!(chords_of(&moved), chords, "by {by}");
    }
    let (here, moved) = (song(SONG), song(SONG).transposed(5));
    let tabs = |song: &Song| -> Vec<SongLine> {
        song.sections()
            .iter()
            .flat_map(|s| s.lines.clone())
            .filter(|line| matches!(line, SongLine::Tab(_)))
            .collect()
    };
    assert_eq!(tabs(&here), tabs(&moved));
    assert!(
        chords_of(&moved).contains(&"C".to_owned()) && chords_of(&moved).contains(&"G7".to_owned())
    );
}

/// `CRD-032`, J2.2: what is not understood is named with its line and still stands where it has words.
#[test]
fn crd032_what_is_not_understood_is_named() {
    let hint = |text: &str| {
        let all = song(text).hints().to_vec();
        assert_eq!(all.len(), 1, "{all:?} in {text}");
        (all[0].line, all[0].kind.clone())
    };
    let (line, kind) = hint("[C]a\n{zorro: 7}\n[C]b");
    assert!(
        line == 2 && matches!(&kind, HintKind::Directive(name) if name.contains("zorro")),
        "{kind:?}"
    );
    let (line, kind) = hint("one\ntwo\n[Zorro]three");
    assert!(
        line == 3 && matches!(&kind, HintKind::Chord(name) if name.contains("Zorro")),
        "{kind:?}"
    );
    let (line, kind) = hint("one\n{soc}\n[C]two");
    assert!(
        (2..=3).contains(&line) && kind == HintKind::NotClosed,
        "{line} {kind:?}"
    );
    let (line, kind) = hint("{define: C never}\n[C]two");
    assert!(
        line == 1 && matches!(kind, HintKind::Fingering(_)),
        "{kind:?}"
    );
    let (line, kind) = hint("one\n{sot}\ne|-?-|\nB|-1-|\nG|---|\n{eot}");
    assert!(
        (2..=6).contains(&line) && matches!(kind, HintKind::Tab(_)),
        "{line} {kind:?}"
    );
    let kept = song("one\n[Zorro]three\n{soc}\n[C]two");
    let words = format!(
        "{:?}",
        kept.sections()
            .iter()
            .map(|s| s
                .lines
                .iter()
                .map(|l| match l {
                    SongLine::Lyrics(pieces) =>
                        pieces.iter().map(|p| p.words.clone()).collect::<String>(),
                    _ => String::new(),
                })
                .collect::<Vec<_>>())
            .collect::<Vec<_>>()
    );
    assert!(
        ["one", "three", "two"].iter().all(|w| words.contains(w)),
        "{words}"
    );
    // What only says how a page of paper looks is passed over.
    assert!(song("{new_page}\n{textsize: 12}\n[C]a").hints().is_empty());
}

/// `CRD-030`: a song brings its own fingerings.
#[test]
fn crd030_a_song_defines_fingerings() {
    let read = song("{define: C base-fret 1 frets x 3 2 0 1 3 fingers 0 3 2 0 1 4}\n[C]a [G]b");
    assert_eq!(
        read.fingering(&chord("C"), &Tuning::guitar())
            .map(|f| f.stops().to_vec()),
        Some(fingering("x32013").stops().to_vec())
    );
    assert!(read.fingering(&chord("G"), &Tuning::guitar()).is_some());
}

/// `CRD-033`, `[limits]`, J2.3: each limit is reached and one more is refused.
#[test]
fn crd033_each_limit_is_exact() {
    assert_eq!(
        (
            MOST_BYTES,
            MOST_LINES,
            MOST_CHORDS,
            MOST_NOTES,
            MOST_STRINGS,
            MOST_FRET
        ),
        (32_768, 600, 1_500, 3_000, 12, 36)
    );
    let read = |text: &str| Song::parse(text, Naming::English).map(|_| ());
    let line = format!("{}\n", "word ".repeat(20));
    let full = line.repeat(MOST_BYTES / line.len());
    let full = format!("{full}{}", "a".repeat(MOST_BYTES - full.len()));
    assert_eq!((full.len(), read(&full)), (MOST_BYTES, Ok(())));
    assert!(read(&format!("{full}a")).is_err());
    assert_eq!(read(&vec!["a"; MOST_LINES].join("\n")), Ok(()));
    assert!(read(&vec!["a"; MOST_LINES + 1].join("\n")).is_err());
    let chords = |count: usize| {
        (0..count)
            .map(|n| if n % 10 == 9 { "[C]a\n" } else { "[C]a " })
            .collect::<String>()
    };
    assert_eq!(read(&chords(MOST_CHORDS)), Ok(()));
    assert!(read(&chords(MOST_CHORDS + 1)).is_err());
    // Six strings with a note of each at every second place.
    let notes = |beats: usize, more: &str| {
        let lines = (0..6).map(|n| {
            format!(
                "|-{}{}|",
                "1-".repeat(beats),
                if n == 0 { more } else { "--" }
            )
        });
        Tab::parse(&lines.collect::<Vec<_>>().join("\n")).map(|_| ())
    };
    assert_eq!(notes(500, "--"), Ok(()));
    assert!(notes(500, "1-").is_err());
    assert!(
        Tuning::new(&["E2"; MOST_STRINGS]).is_ok()
            && Tuning::new(&["E2"; MOST_STRINGS + 1]).is_err()
    );
    assert!(
        Fingering::new(&[Stop::Open; MOST_STRINGS]).is_ok()
            && Fingering::new(&[Stop::Open; MOST_STRINGS + 1]).is_err()
    );
    assert!(
        Fingering::new(&[Stop::Fret(MOST_FRET)]).is_ok()
            && Fingering::new(&[Stop::Fret(MOST_FRET + 1)]).is_err()
    );
}

/// `CRD-034`, J2.3: 4,000 texts put together from signs are each answered.
#[test]
fn crd034_every_text_is_answered() {
    let pieces = [
        "[",
        "]",
        "{",
        "}",
        ":",
        "C",
        "Am7",
        "#",
        "b",
        "/",
        "|",
        "-",
        "e|",
        "12",
        "h",
        "p",
        "~",
        "<",
        ">",
        "(",
        ")",
        "x",
        "\n",
        " ",
        "soc",
        "eoc",
        "start_of_tab",
        "end_of_tab",
        "start_of_grid",
        "define",
        "transpose",
        "chorus",
        "-99",
        "\\",
        "é",
        "\u{202E}",
        "\u{301}",
        "𝄞",
        "\0",
        "\t",
        "base-fret",
        "frets",
    ];
    // A fixed row of numbers, so that each run reads the same texts.
    let mut number = 7_u64;
    let mut next = |below: usize| {
        number = number
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (number >> 33) as usize % below
    };
    for _ in 0..4_000 {
        let text: String = (0..1 + next(30))
            .map(|_| pieces[next(pieces.len())])
            .collect();
        for naming in [Naming::English, Naming::German] {
            if let Ok(song) = Song::parse(&text, naming) {
                let _ = song.transposed(5);
            }
            let _ = Chord::parse(&text, naming);
        }
        let _ = (
            Tab::parse(&text),
            Fingering::parse(&text),
            Tuning::new(&[&text]),
        );
    }
}

/// `CRD-050`: the debug output of a song and of a tablature holds no text of them.
#[test]
fn crd050_debug_output_holds_no_text() {
    let read = song(
        "{title: Zorro}\n{artist: Zorro}\n{soc: Zorro}\n[C]Zorro\n{eoc}\n{comment: Zorro}\n{zorro}\n{start_of_abc}\nZorro\n{end_of_abc}",
    );
    assert!(
        !format!("{read:?} {read:#?}")
            .to_lowercase()
            .contains("zorro"),
        "{read:?}"
    );
    let read = tab(&format!("Zorro says\n\nZorro\n{}", on_first("-1-")));
    assert!(
        !format!("{read:?} {read:#?}")
            .to_lowercase()
            .contains("zorro"),
        "{read:?}"
    );
}

/// `CRD-021`: a sign belongs to the note beside it, not to another one of its line.
#[test]
fn crd021_a_sign_belongs_to_its_note() {
    for (line, touch) in [
        ("-5-7~--5-", Touch::Vibrato),
        ("-5-7v--5-", Touch::Vibrato),
        ("-5-(7)-5-", Touch::Ghost),
        ("-5-<7>-5-", Touch::Harmonic),
        ("-5-t7--5-", Touch::Tap),
    ] {
        let read = tab(&on_first(line));
        let notes: Vec<_> = read
            .beats()
            .flat_map(|(_, beat)| beat.notes().to_vec())
            .collect();
        let all: Vec<_> = notes
            .iter()
            .map(|n| (n.fret(), n.touches().to_vec()))
            .collect();
        let want = [(Some(5), vec![]), (Some(7), vec![touch]), (Some(5), vec![])];
        assert_eq!(all, want, "{line}");
    }
}

/// `CRD-030`, `[song] directives`: the other details, and sections in their long and short form.
#[test]
fn crd030_all_details_are_read() {
    let read = song(
        "{lyricist: Ann}\n{arranger: Bob}\n{album: Hills}\n{year: 2026}\n{duration: 3:20}\n\
         {start_of_chorus}\n[C]one\n{end_of_chorus}\n{start_of_odd}\n[F]two\n{end_of_odd}",
    );
    assert!(read.hints().is_empty(), "{:?}", read.hints());
    for (detail, text) in [
        (Detail::Lyricist, "Ann"),
        (Detail::Arranger, "Bob"),
        (Detail::Album, "Hills"),
        (Detail::Year, "2026"),
        (Detail::Duration, "3:20"),
    ] {
        assert_eq!(read.detail(detail), Some(text), "{detail:?}");
    }
    let kinds: Vec<_> = read.sections().iter().map(|s| s.kind.clone()).collect();
    assert!(
        kinds.contains(&SectionKind::Chorus) && kinds.contains(&SectionKind::Other("odd".into())),
        "{kinds:?}"
    );
    assert!(song("{chord: Am}\n[C]a").hints().is_empty());
}

/// `CRD-033`, `[limits]`: a tablature has limits of its own text and strings.
#[test]
fn crd033_tablature_has_limits() {
    let strings = |count: usize| vec!["|-1-|"; count].join("\n");
    assert!(Tab::parse(&strings(12)).is_ok());
    assert!(Tab::parse(&strings(13)).is_err());
    let words = |bytes: usize| {
        let lines = on_first("-1-");
        format!("{}\n{lines}", "a".repeat(bytes - lines.len() - 1))
    };
    assert_ne!(
        Tab::parse(&words(MOST_BYTES)).err(),
        Some(ChordError::TooLong)
    );
    assert_eq!(
        Tab::parse(&words(MOST_BYTES + 1)).err(),
        Some(ChordError::TooLong)
    );
}
