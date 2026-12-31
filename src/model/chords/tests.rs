use super::*;

fn chord(text: &str) -> Chord {
    text.parse().unwrap()
}

fn tones(text: &str) -> Vec<u8> {
    let all = chord(text).tones();
    (0..12).filter(|n| all >> n & 1 == 1).collect()
}

#[test]
fn crd001_a_name_gives_the_notes_of_a_chord() {
    for (name, expected) in [
        ("C", &[0, 4, 7][..]),
        ("Am", &[0, 3, 7]),
        ("G7", &[0, 4, 7, 10]),
        ("Gmaj7", &[0, 4, 7, 11]),
        ("GM7", &[0, 4, 7, 11]),
        ("G△7", &[0, 4, 7, 11]),
        ("Am(maj7)", &[0, 3, 7, 11]),
        ("Bm7b5", &[0, 3, 6, 10]),
        ("Bø", &[0, 3, 6, 10]),
        ("Bdim", &[0, 3, 6]),
        ("B°7", &[0, 3, 6, 9]),
        ("Caug", &[0, 4, 8]),
        ("C+7", &[0, 4, 8, 10]),
        ("C7+5", &[0, 4, 8, 10]),
        ("Dsus4", &[0, 5, 7]),
        ("Dsus", &[0, 5, 7]),
        ("D7sus4", &[0, 5, 7, 10]),
        ("Dsus2", &[0, 2, 7]),
        ("D2", &[0, 2, 7]),
        ("Cadd9", &[0, 2, 4, 7]),
        ("C6", &[0, 4, 7, 9]),
        ("C6/9", &[0, 2, 4, 7, 9]),
        ("C69", &[0, 2, 4, 7, 9]),
        ("C9", &[0, 2, 4, 7, 10]),
        ("C7b9", &[0, 1, 4, 7, 10]),
        ("C7(#9)", &[0, 3, 4, 7, 10]),
        ("C(b5)", &[0, 4, 6]),
        ("C13", &[0, 2, 4, 7, 9, 10]),
        ("C11", &[0, 2, 4, 5, 7, 10]),
        ("C7alt", &[0, 1, 3, 4, 6, 8, 10]),
        ("E5", &[0, 7]),
        ("C(no3)", &[0, 7]),
    ] {
        assert_eq!(tones(name), expected, "{name}");
    }
}

#[test]
fn crd001_what_is_no_chord_is_refused() {
    for text in [
        "",
        "H",
        "c",
        "Hello",
        "Amen",
        "Cx",
        "C77",
        "Dad",
        "A/",
        "C/x",
        "N.C.",
        "Cadd",
        "C#####",
        "Cmmmmmmmmmmm",
        "Bridge",
        "C1",
        "C3",
    ] {
        assert_eq!(text.parse::<Chord>(), Err(ChordError::NoChord), "{text}");
    }
}

#[test]
fn crd002_names_are_written_one_way_and_read_again() {
    for (text, name) in [
        ("Bbmaj7/D", "B♭maj7/D"),
        ("F#min7", "F♯m7"),
        ("C-7", "Cm7"),
        ("C(b5)", "C(♭5)"),
        ("C7b5", "C7♭5"),
        ("C6/9", "C6/9"),
        ("C6/9/E", "C6/9/E"),
        ("Asus", "Asus4"),
        ("G°", "Gdim"),
    ] {
        let read = chord(text);
        assert_eq!(read.to_string(), name);
        assert_eq!(chord(name), read);
    }
}

#[test]
fn crd003_german_names_differ_at_b() {
    let german = |text: &str| Chord::parse(text, Naming::German).unwrap();
    for (text, english, written) in [
        ("H", "B", "H"),
        ("B", "B♭", "B"),
        ("Hm7", "Bm7", "Hm7"),
        ("a", "Am", "Am"),
        ("fis", "F♯m", "F♯m"),
        ("Es", "E♭", "E♭"),
        ("As7", "A♭7", "A♭7"),
        ("Asus4", "Asus4", "Asus4"),
        ("Es/B", "E♭/B♭", "E♭/B"),
        ("Hb", "B♭", "B"),
    ] {
        assert_eq!(german(text).to_string(), english, "{text}");
        assert_eq!(german(text).name(Naming::German), written, "{text}");
    }
}

#[test]
fn crd004_a_chord_moves_with_its_bass() {
    for (from, steps, to) in [
        ("C", 1, "D♭"),
        ("Cm", 1, "C♯m"),
        ("G/B", 2, "A/C♯"),
        ("G/B", -2, "F/A"),
        ("E", 13, "F"),
        ("A", -1, "A♭"),
        ("F♯m7", 0, "F♯m7"),
        ("D", 12, "D"),
        ("Am", i32::MIN, "C♯m"),
    ] {
        assert_eq!(
            chord(from).transposed(steps).to_string(),
            to,
            "{from} {steps}"
        );
    }
}

#[test]
fn crd010_fingers_are_read_and_barres_found() {
    let f = Fingering::parse("133211").unwrap();
    let whole = Barre {
        fret: 1,
        strings: [0, 5],
    };
    assert_eq!(f.barres(), [whole]);
    let f = Fingering::parse("x02220").unwrap();
    assert_eq!(f.barres(), []);
    let one = Barre {
        fret: 2,
        strings: [2, 4],
    };
    assert_eq!(f.fingers("--111-").barres(), [one]);
    let high = Fingering::parse("x-10-12-12-12-10").unwrap();
    assert_eq!(high.frets(), Some([10, 12]));
    assert_eq!(high, Fingering::parse("X 10 12 12 12 10").unwrap());
    for text in ["", "x3201y", "1-9", "40 40", "0000000000000", "é"] {
        let read = Fingering::parse(text);
        assert_eq!(read, Err(ChordError::NoFingering), "{text}");
    }
    let odd = f_of("x32010").fingers("éé");
    assert_eq!(odd.finger(0), None);
}

fn f_of(text: &str) -> Fingering {
    Fingering::parse(text).unwrap()
}

/// Every fingering that the library knows sounds its chord: no other note, and none missing but the
/// fifth.
#[test]
fn crd011_known_fingerings_sound_their_chords() {
    let all = known::all();
    assert!(all.len() > 250, "{}", all.len());
    for (name, tuning) in all {
        let chord = chord(&name);
        let found = Fingering::known(&chord, &tuning);
        let found = found.unwrap_or_else(|| panic!("{name}"));
        let sounds: Vec<u8> = tuning.sounding(&found).into_iter().flatten().collect();
        let root = chord.root().place();
        let above: Vec<u8> = sounds.iter().map(|p| (p + 12 - root) % 12).collect();
        let bass = chord.bass().map(Note::place);
        for (place, above) in sounds.iter().zip(&above) {
            let belongs = chord.tones() >> above & 1 == 1 || bass == Some(*place);
            assert!(belongs, "{name}: {found:?} sounds {above}");
        }
        for n in 0..12 {
            // A ninth chord of four strings leaves out more than its fifth.
            let needed = chord.tones() >> n & 1 == 1 && n != 7;
            assert!(!needed || above.contains(&n), "{name}: {found:?} lacks {n}");
        }
        if tuning == Tuning::guitar() {
            assert_eq!(sounds[0], bass.unwrap_or(root), "{name}: its lowest note");
        }
        // Two strings under one finger lie at one fret, and no finger is said for an open string.
        for (string, stop) in found.stops().iter().enumerate() {
            let pressed = matches!(stop, Stop::Fret(_));
            assert_eq!(found.finger(string).is_some(), pressed, "{name}");
        }
        for finger in ['1', '2', '3', '4'] {
            let on = (0..found.stops().len()).filter(|s| found.finger(*s) == Some(finger));
            let frets: std::collections::HashSet<_> = on.map(|s| found.stops()[s]).collect();
            assert!(frets.len() < 2, "{name}: finger {finger}");
        }
    }
    let bass = Tuning::bass();
    assert_eq!(Fingering::known(&chord("C"), &bass), None);
    let guitar = Tuning::guitar();
    assert_eq!(Fingering::known(&chord("C/A♭"), &guitar), None);
}

#[test]
fn crd012_a_tuning_has_octaves() {
    assert_eq!(Tuning::guitar().count(), 6);
    assert!(Tuning::new(&["E2", "Cb3", "B#3"]).is_ok());
    for bad in [&["E"][..], &[], &["E22"], &["X2"], &["E2"; 13]] {
        assert_eq!(Tuning::new(bad), Err(ChordError::NoTuning));
    }
    // C flat lies right below C of the same number.
    let strings = Tuning::new(&["Cb3", "B2"]).unwrap();
    assert_eq!(strings.height(0, 0), strings.height(1, 0));
}

const LICK: &str = "
Intro
  Am              G
e|--------5h8p5---|-3-----3-|  x2
B|-----5---------8|---3-3---|
G|--5/7-------7b9-|-0--0--0-|
D|-7~-------------|---------|
A|----------------|--x--x---|
E|-5--------------|-3-------|
Slowly";

#[test]
fn crd020_lines_of_strings_are_read() {
    let tab = Tab::parse(LICK).unwrap();
    assert_eq!(tab.strings(), ["e", "B", "G", "D", "A", "E"]);
    assert_eq!(tab.bars(), 2);
    assert_eq!(tab.bars[0].heading, "Intro");
    assert_eq!(tab.remarks(), ["x2", "Slowly"]);
    let beats: Vec<_> = tab.beats().map(|(_, beat)| beat).collect();
    assert_eq!(beats[0].words(), "Am");
    assert_eq!(beats[0].notes().len(), 2);
    assert_eq!(beats[0].notes()[0].touches(), [Touch::Vibrato]);
    assert_eq!(beats[1].notes()[0].touches(), [Touch::Slide { up: true }]);
    let bent = tab.beats().flat_map(|(_, beat)| beat.notes());
    let bent = bent.filter(|note| note.touches().contains(&Touch::Bend(4)));
    assert_eq!(bent.count(), 1);
    let hammer = beats.iter().flat_map(|beat| beat.notes());
    let hammer: Vec<_> = hammer.filter(|n| n.string() == 1).collect();
    assert_eq!(hammer[0].touches(), [Touch::Hammer]);
    assert_eq!(hammer[1].touches(), [Touch::Pull]);
    assert_eq!(hammer[2].touches(), []);
    let second: Vec<_> = tab.beats().filter(|(bar, _)| *bar == 1).collect();
    assert_eq!(second[0].1.words(), "G");
    assert_eq!(second[0].1.notes().len(), 3);
}

fn one(line: &str) -> Vec<(Option<u8>, Vec<Touch>)> {
    let tab = Tab::parse(line).unwrap();
    let notes = tab.beats().flat_map(|(_, beat)| beat.notes().to_vec());
    notes.map(|n| (n.fret(), n.touches().to_vec())).collect()
}

#[test]
fn crd021_the_signs_of_a_line() {
    assert_eq!(
        one("--12-57-"),
        [(Some(12), vec![]), (Some(5), vec![]), (Some(7), vec![])]
    );
    assert_eq!(
        one("--7b9r7--(5)--<12>--x--t12--"),
        [
            (Some(7), vec![Touch::Bend(4), Touch::Release]),
            (Some(5), vec![Touch::Ghost]),
            (Some(12), vec![Touch::Harmonic]),
            (None, vec![]),
            (Some(12), vec![Touch::Tap]),
        ]
    );
    assert_eq!(
        one("--/7\\5--9s12-|-/3--"),
        [
            (
                Some(7),
                vec![Touch::SlideIn { up: true }, Touch::Slide { up: false }]
            ),
            (Some(5), vec![]),
            (Some(9), vec![Touch::Slide { up: true }]),
            (Some(12), vec![]),
            (Some(3), vec![Touch::SlideIn { up: true }]),
        ]
    );
    let wrong = Tab::parse("e|--3--|\nB|--?--|");
    let error = ChordError::UnknownSign { line: 2, sign: '?' };
    assert_eq!(wrong, Err(error));
    assert!(matches!(
        Tab::parse("--h3--"),
        Err(ChordError::UnknownSign { .. })
    ));
}

#[test]
fn crd022_parts_that_are_played_again() {
    let tab = Tab::parse("G|:-0-2-|-4---:|-5--||\nD|:-----|-----:|----||").unwrap();
    let repeats: Vec<_> = tab.bars.iter().map(|bar| bar.repeat).collect();
    assert_eq!(repeats, [[true, false], [false, true], [false, false]]);
    let dots = Tab::parse("G||--0-2--||\nD||o-----o||\nA||o-----o||\nE||-------||").unwrap();
    assert_eq!(dots.bars.len(), 1);
    assert_eq!(dots.bars[0].repeat, [true, true]);
}

#[test]
fn crd023_a_number_of_two_digits_and_one_sound_together() {
    let tab = Tab::parse("e|-10--7-|\nB|--9-10-|\nG|-9---8-|").unwrap();
    let counts: Vec<_> = tab.beats().map(|(_, b)| b.notes().len()).collect();
    assert_eq!(counts, [3, 3]);
}

/// A longer name moves the signs of its line, and a text often loses the spaces before its first line.
#[test]
fn crd020_strings_begin_at_the_same_place() {
    for text in ["F#|-2-|\nB|-3-|\nE|---|", "e|-2-|\n   B|-3-|\n   G|---|"] {
        let tab = Tab::parse(text).unwrap();
        assert_eq!((tab.bars(), tab.beats().count()), (1, 1), "{text}");
        assert_eq!(tab.beats().next().unwrap().1.notes().len(), 2);
    }
}

#[test]
fn crd024_what_is_no_tablature_is_refused() {
    let uneven = "e|-0-|\nB|-1-|\n\ne|-0-|\nB|-1-|\nG|-1-|";
    assert_eq!(Tab::parse(uneven), Err(ChordError::Uneven(4)));
    for text in ["", "Hello", "e|----|", "a - b"] {
        assert_eq!(Tab::parse(text), Err(ChordError::Empty), "{text}");
    }
    let long = "-1".repeat(MOST_BYTES);
    assert_eq!(Tab::parse(&long), Err(ChordError::TooLong));
    let many = format!("{}-", "-1".repeat(MOST_NOTES + 1));
    assert_eq!(Tab::parse(&many), Err(ChordError::TooLong));
    let guitar = Tab::new(&Tuning::guitar());
    for note in [TabNote::new(0, 1), TabNote::new(7, 1), TabNote::new(1, 37)] {
        let wrong = guitar.clone().bar([Beat::new([note])]);
        assert_eq!(wrong, Err(ChordError::NoPlace));
    }
}

const SONG: &str = "\
{title: Scarborough Fair}
{st: Traditional}
{key: Em}
{capo: 2}
# a remark for nobody
{define: Em9 base-fret 7 frets x 1 3 1 1 1 fingers - 1 3 1 1 1}

{start_of_verse: Verse 1}
Are you [Em]going to [D]Scarborough [Em]Fair?
[G]Parsley, sage, rose[A]mary and [Em]thyme
{end_of_verse}

{c: Softly}
{soc}
[Em9]La [N.C.]la [*slow]la [Emoll]la
{eoc}
{chorus}
{sot}
e|--0--|
B|--0--|
{eot}
{start_of_grid}
| Em . . . | D . G . |
{end_of_grid}
{unknown: 3}
";

#[test]
fn crd030_a_song_is_read() {
    let song = Song::parse(SONG, Naming::English).unwrap();
    assert_eq!(song.detail(Detail::Title), Some("Scarborough Fair"));
    assert_eq!(song.detail(Detail::Capo), Some("2"));
    assert_eq!(song.key(), Some(&chord("Em")));
    let kinds: Vec<_> = song.sections().iter().map(|s| s.kind.clone()).collect();
    use SectionKind as K;
    assert_eq!(
        kinds,
        [K::Verse, K::Plain, K::Chorus, K::Recall, K::Tab, K::Grid]
    );
    assert_eq!(song.sections()[0].label, "Verse 1");
    let SongLine::Lyrics(pieces) = &song.sections()[0].lines[0] else {
        panic!("words");
    };
    let words: Vec<_> = pieces.iter().map(|p| p.words.as_str()).collect();
    assert_eq!(words, ["Are you ", "going to ", "Scarborough ", "Fair?"]);
    assert_eq!(pieces[1].over, Some(ChordMark::Chord(chord("Em"))));
    let hints: Vec<_> = song
        .hints()
        .iter()
        .map(|h| (h.line, h.kind.clone()))
        .collect();
    assert_eq!(
        hints,
        [
            (15, HintKind::Chord("Emoll".into())),
            (25, HintKind::Directive("unknown".into())),
        ]
    );
    let own = song.fingering(&chord("Em9"), &Tuning::guitar()).unwrap();
    assert_eq!(own.stops()[1], Stop::Fret(7));
    assert_eq!(own.finger(2), Some('3'));
    let names: Vec<_> = song.chords().iter().map(ToString::to_string).collect();
    assert_eq!(names, ["Em", "D", "G", "A", "Em9"]);
}

#[test]
fn crd031_a_song_moves_as_a_whole() {
    let song = Song::parse(SONG, Naming::English).unwrap();
    let higher = song.transposed(3);
    let names: Vec<_> = higher.chords().iter().map(ToString::to_string).collect();
    assert_eq!(names, ["Gm", "F", "B♭", "C", "Gm9"]);
    assert_eq!(higher.key(), Some(&chord("Gm")));
    assert_eq!(song.transposed(12), song);
    // In E flat minor the chords keep their places in the key.
    let sharp = song.transposed(-1);
    let names: Vec<_> = sharp.chords().iter().map(ToString::to_string).collect();
    assert_eq!(names, ["E♭m", "D♭", "G♭", "A♭", "E♭m9"]);
}

#[test]
fn crd032_what_an_author_forgets_is_said_and_shown() {
    let song = Song::parse("{soc}\n[G]la [D la\n{sov}\nla", Naming::English).unwrap();
    let hints: Vec<_> = song
        .hints()
        .iter()
        .map(|h| (h.line, h.kind.clone()))
        .collect();
    assert_eq!(hints, [(1, HintKind::NotClosed), (3, HintKind::NotClosed)]);
    let SongLine::Lyrics(pieces) = &song.sections()[0].lines[0] else {
        panic!("words");
    };
    assert_eq!(pieces[0].words, "la [D la");
    let broken = "{sot}\ne|-0-|\nB|-?-|\n{eot}";
    let song = Song::parse(broken, Naming::English).unwrap();
    let sign = ChordError::UnknownSign { line: 3, sign: '?' };
    assert_eq!(song.hints()[0].kind, HintKind::Tab(sign));
    let shown = &song.sections()[0].lines;
    assert_eq!(shown[1], SongLine::AsWritten("B|-?-|".into()));
}

#[test]
fn crd033_too_much_is_refused() {
    let read = |text: &str| Song::parse(text, Naming::English);
    assert_eq!(read(""), Err(ChordError::Empty));
    assert_eq!(read("\n\n# x\n"), Err(ChordError::Empty));
    assert_eq!(
        read(&"a\n".repeat(MOST_LINES + 1)),
        Err(ChordError::TooLong)
    );
    assert_eq!(
        read(&"[A]".repeat(MOST_CHORDS + 1)),
        Err(ChordError::TooLong)
    );
    assert_eq!(read(&"a".repeat(MOST_BYTES + 1)), Err(ChordError::TooLong));
    let hints = read(&"{nonsense}\nx\n".repeat(MOST_LINES / 2)).unwrap();
    assert_eq!(hints.hints().len(), 50);
}

#[test]
fn crd050_the_debug_output_holds_no_words() {
    let song = Song::parse(SONG, Naming::English).unwrap();
    let said = format!("{song:?} {:?}", song.sections());
    assert!(!said.contains("Scar"), "{said}");
    let tab = Tab::parse("Secret\ne|-0-|\n").unwrap();
    assert!(!format!("{:?}", tab.bars).contains("Secret"));
}

/// Texts that nobody would write end in an answer, never in a panic.
#[test]
fn crd034_any_text_is_answered() {
    let signs = [
        "{",
        "}",
        "[",
        "]",
        "|",
        "-",
        "\n",
        "e|",
        "3",
        "h",
        "b",
        "(",
        "é",
        "{sot}",
        "{define: ",
        "r",
        "/",
        " ",
        ":",
        "o",
        "x",
        "12",
        "♯",
        "A",
        "{sog}\n",
        "{key: ",
        "7",
        "~",
        "label=\"",
        "é|--",
    ];
    let mut seed = 7_u32;
    for _ in 0..4_000 {
        let mut text = String::new();
        for _ in 0..24 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            text.push_str(signs[(seed >> 16) as usize % signs.len()]);
        }
        let letters = |words: &str, size: f32| words.chars().count() as f32 * size * 0.6;
        let m = Metrics {
            size: 13.0,
            small: 11.0,
            fine: 1.0,
            line: 1.25,
            strong: 3.0,
        };
        if let Ok(tab) = Tab::parse(&text) {
            let _ = systems(&tab, 300.0, m, &letters, Some(0));
        }
        for naming in [Naming::English, Naming::German] {
            let _ = Chord::parse(&text, naming);
            if let Ok(song) = Song::parse(&text, naming) {
                let _ = song.transposed(5);
            }
        }
        if let Ok(found) = Fingering::parse(&text) {
            let _ = diagram(&found.fingers(&text), &[], true, m);
        }
    }
}

#[test]
fn crd025_no_line_is_wider_than_the_room_and_all_bars_are_there() {
    let bars = "e|-0-2-3-5-|\nB|-1-----1-|\n".repeat(20);
    let tab = Tab::parse(&bars).unwrap();
    let letters = |words: &str, size: f32| words.chars().count() as f32 * size * 0.6;
    let m = Metrics {
        size: 13.0,
        small: 11.0,
        fine: 1.0,
        line: 1.25,
        strong: 3.0,
    };
    for width in [90.0, 300.0, 1000.0] {
        let lines = systems(&tab, width, m, &letters, None);
        let drawn: Vec<_> = lines
            .iter()
            .flat_map(|l| &l.bars)
            .map(|(at, _)| *at)
            .collect();
        assert_eq!(drawn, (0..20).collect::<Vec<_>>());
        for line in &lines {
            assert!(
                line.sheet.size[0] <= width + 0.01,
                "{} in {width}",
                line.sheet.size[0]
            );
        }
        // All lines but the last one are as wide as the room.
        let full = &lines[..lines.len() - 1];
        assert!(full.iter().all(|line| line.sheet.size[0] > width - 1.0));
    }
}

/// Whatever parts a name has, in any order: what is written is read again as the same chord.
#[test]
fn crd002_every_name_that_is_written_is_read_again() {
    for text in ["C7(9)", "C7(13)", "Cmaj7(9)", "Cadd9 11", "C7#9(13)"] {
        assert_eq!(chord(&chord(text).to_string()), chord(text), "{text}");
    }
    assert_eq!(chord("Am(add9)").to_string(), "Amadd9");
    assert_eq!(chord("Amadd9"), chord("Am(add9)"));
    assert_eq!(chord("Cmaug").tones(), chord("Cm#5").tones());
    let parts = [
        "m", "maj", "dim", "ø", "aug", "sus2", "sus4", "add9", "add11", "5", "6", "7", "9", "11",
        "13", "#5", "b9", "#11", "alt", "no3", "6/9",
    ];
    for root in ["C", "A", "E", "Bb", "D"] {
        for first in parts {
            for second in parts {
                for third in ["", "7", "13", "(b5)", "add9", "sus4"] {
                    let text = format!("{root}({first})({second})({third})/G");
                    let Ok(chord) = Chord::parse(&text, Naming::English) else {
                        panic!("{text}");
                    };
                    for naming in [Naming::English, Naming::German] {
                        let name = chord.name(naming);
                        assert_eq!(
                            Chord::parse(&name, naming).as_ref(),
                            Ok(&chord),
                            "{text} {name}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn crd003_a_flat_behind_a_german_b_is_the_same_note() {
    let read = |text| Chord::parse(text, Naming::German).unwrap();
    assert_eq!(read("Bb"), read("B"));
    assert_eq!(read("B♭7").to_string(), "B♭7");
}

#[test]
fn crd020_frames_and_rhythms_are_no_strings() {
    let six = "e|-0-|\nB|-1-|\nG|-0-|";
    for text in [
        format!("--- Intro ---\n{six}"),
        format!("{six}\n-----------\n{six}"),
        format!("-----\n{six}\n-----"),
        format!("{six}\nD--D--U"),
        format!("--- solo ---\n{six}"),
    ] {
        let tab = Tab::parse(&text).unwrap_or_else(|e| panic!("{e:?}: {text}"));
        assert_eq!(tab.strings().len(), 3, "{text}");
    }
    // Six strings without names may be silent for a while.
    let silent = Tab::parse("-----\n--1--\n-----\n--2--\n-----\n-----").unwrap();
    assert_eq!(silent.strings().len(), 6);
}

#[test]
fn crd025_words_that_are_too_long_end_early() {
    let words = "a-very-long-word-that-has-no-end-in-sight-at-all";
    let text = format!("  {words}\ne|-0-2-|:\nB|-1---|:");
    let tab = Tab::parse(&text).unwrap();
    let letters = |words: &str, size: f32| words.chars().count() as f32 * size * 0.6;
    let m = Metrics {
        size: 13.0,
        small: 11.0,
        fine: 1.0,
        line: 1.25,
        strong: 3.0,
    };
    for repeats in [false, true] {
        let tab = tab.clone().repeat(repeats, repeats);
        for system in systems(&tab, 328.0, m, &letters, None) {
            assert!(system.sheet.size[0] <= 328.01, "{}", system.sheet.size[0]);
            for part in &system.sheet.parts {
                if let Part::Words(at, words, size, _) = part {
                    let end = at[0] + letters(words, *size) / 2.0;
                    assert!(end <= 328.01, "{words}: {end}");
                }
            }
        }
    }
}

#[test]
fn crd030_a_text_moves_its_chords_grids_and_key() {
    let text = "{key: C}\n{transpose: 2}\n[C]la [F]la\n\n{sog}\n| C . F . |\n{eog}";
    for text in [
        text.to_owned(),
        text.replace("{key: C}\n{transpose: 2}", "{transpose: 2}\n{key: C}"),
    ] {
        let song = Song::parse(&text, Naming::English).unwrap();
        assert_eq!(song.key(), Some(&chord("D")));
        assert_eq!(song.chords(), [&chord("D"), &chord("G")]);
        let SongLine::Grid(cells) = &song.sections()[1].lines[0] else {
            panic!("a grid");
        };
        assert_eq!(cells[1], GridCell::Chord(chord("D")));
    }
    // A song that changes its key on the way keeps the one that it begins with.
    let song = Song::parse("{key: C}\n[C]la\n{transpose: 2}\n[C]la", Naming::English).unwrap();
    assert_eq!(song.key(), Some(&chord("C")));
}

#[test]
fn crd030_a_number_is_a_name_but_for_a_grid() {
    let text =
        "{sov: 2}\nla\n{eov}\n{soc: 1}\nla\n{eoc}\n{chorus: 1}\n{sog: 1+4x2+4}\n| C |\n{eog}";
    let song = Song::parse(text, Naming::English).unwrap();
    let labels: Vec<_> = song.sections().iter().map(|s| s.label.as_str()).collect();
    assert_eq!(labels, ["2", "1", "1", ""]);
}

#[test]
fn crd032_a_hint_names_the_line_of_the_whole_text() {
    let text = "{sot}\n# a remark\ne|-0-|\nB|-?-|\n{eot}";
    let song = Song::parse(text, Naming::English).unwrap();
    let error = ChordError::UnknownSign { line: 4, sign: '?' };
    assert_eq!(song.hints()[0].kind, HintKind::Tab(error));
}

#[test]
fn sec006_long_words_over_the_strings_are_not_measured_letter_by_letter() {
    let words = "x".repeat(30_000);
    let tab = Tab::parse(&format!("   {words}\ne|--3--5--|\nB|--1--1--|")).unwrap();
    assert!(tab.beats().any(|(_, beat)| beat.words().len() > 20_000));
    let measured = std::cell::Cell::new(0);
    let letters = |words: &str, size: f32| {
        measured.set(measured.get() + words.len());
        words.chars().count() as f32 * size * 0.6
    };
    let m = Metrics {
        size: 13.0,
        small: 11.0,
        fine: 1.0,
        line: 1.25,
        strong: 3.0,
    };
    let lines = systems(&tab, 300.0, m, &letters, None);
    assert!(lines.len() <= 2);
    assert!(measured.get() < 10_000, "{}", measured.get());
}
