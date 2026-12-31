//! Fingerings that players use often. A test checks each against the notes of its chord.

use super::{Chord, Fingering, Naming, Stop, Tuning};

/// A chord, its frets and its fingers.
type Open = (&'static str, &'static str, &'static str);

/// Chords of a guitar with open strings.
const GUITAR: [Open; 43] = [
    ("C", "x32010", "-32-1-"),
    ("C7", "x32310", "-3241-"),
    ("Cmaj7", "x32000", "-32---"),
    ("Cadd9", "x32030", "-21-3-"),
    ("C/G", "332010", "342-1-"),
    ("C/E", "032010", "-32-1-"),
    ("D", "xx0232", "---132"),
    ("Dm", "xx0231", "---231"),
    ("D7", "xx0212", "---213"),
    ("Dm7", "xx0211", "---211"),
    ("Dmaj7", "xx0222", "---111"),
    ("Dsus4", "xx0233", "---123"),
    ("Dsus2", "xx0230", "---13-"),
    ("D/F#", "200232", "1--243"),
    ("E", "022100", "-231--"),
    ("Em", "022000", "-23---"),
    ("E7", "020100", "-2-1--"),
    ("Em7", "022030", "-12-3-"),
    ("Emaj7", "021100", "-312--"),
    ("Esus4", "022200", "-234--"),
    ("Fmaj7", "xx3210", "--321-"),
    ("G", "320003", "21---3"),
    ("G7", "320001", "32---1"),
    ("Gmaj7", "320002", "31---2"),
    ("G6", "320000", "21----"),
    ("G/B", "x20003", "-1---2"),
    ("A", "x02220", "--123-"),
    ("Am", "x02210", "--231-"),
    ("A7", "x02020", "--1-2-"),
    ("Am7", "x02010", "--2-1-"),
    ("Amaj7", "x02120", "--213-"),
    ("Asus4", "x02230", "--123-"),
    ("Asus2", "x02200", "--12--"),
    ("Am/G", "302210", "4-231-"),
    ("Am/E", "002210", "--231-"),
    ("A/E", "002220", "--123-"),
    ("B7", "x21202", "-213-4"),
    ("Bm7", "x20202", "-1-2-3"),
    ("E9", "020102", "-2-1-3"),
    ("Em9", "020002", "-1---2"),
    ("A6", "x02222", "--1111"),
    ("Am6", "x02212", "--2314"),
    ("A9", "x02423", "--1423"),
];

/// Chords of a ukulele that no movable shape gives as well.
const UKULELE: [Open; 27] = [
    ("C", "0003", "---3"),
    ("C7", "0001", "---1"),
    ("Cmaj7", "0002", "---2"),
    ("C6", "0000", "----"),
    ("Cm", "0333", "-111"),
    ("D", "2220", "123-"),
    ("Dm", "2210", "231-"),
    ("D7", "2223", "1112"),
    ("Dm7", "2213", "2314"),
    ("E", "4442", "2341"),
    ("Em", "0432", "-321"),
    ("E7", "1202", "12-3"),
    ("Em7", "0202", "-1-2"),
    ("F", "2010", "2-1-"),
    ("Fm", "1013", "1-24"),
    ("F7", "2313", "2314"),
    ("Fmaj7", "2413", "2413"),
    ("G", "0232", "-132"),
    ("Gm", "0231", "-231"),
    ("G7", "0212", "-213"),
    ("Gmaj7", "0222", "-111"),
    ("A", "2100", "21--"),
    ("Am", "2000", "2---"),
    ("A7", "0100", "-1--"),
    ("Am7", "0000", "----"),
    ("F#m", "2120", "213-"),
    ("Asus4", "2200", "12--"),
];

/// A shape that moves along the strings: what is built on the root, the frets above the one where the
/// root lies, and the fingers. `None` is a string that is not played.
type Movable = (&'static str, &'static [Option<i8>], &'static str);

const fn at(fret: i8) -> Option<i8> {
    Some(fret)
}

const X: Option<i8> = None;

/// Shapes of a guitar with the root on the lowest string.
const ON_E: [Movable; 7] = [
    ("", &[at(0), at(2), at(2), at(1), at(0), at(0)], "134211"),
    ("m", &[at(0), at(2), at(2), at(0), at(0), at(0)], "134111"),
    ("7", &[at(0), at(2), at(0), at(1), at(0), at(0)], "131211"),
    ("m7", &[at(0), at(2), at(0), at(0), at(0), at(0)], "131111"),
    ("maj7", &[at(0), X, at(1), at(1), at(0), X], "1-342-"),
    (
        "sus4",
        &[at(0), at(2), at(2), at(2), at(0), at(0)],
        "123411",
    ),
    ("5", &[at(0), at(2), at(2), X, X, X], "134---"),
];

/// Shapes of a guitar with the root on the string above.
const ON_A: [Movable; 13] = [
    ("", &[X, at(0), at(2), at(2), at(2), at(0)], "-12341"),
    ("m", &[X, at(0), at(2), at(2), at(1), at(0)], "-13421"),
    ("7", &[X, at(0), at(2), at(0), at(2), at(0)], "-13141"),
    ("m7", &[X, at(0), at(2), at(0), at(1), at(0)], "-13121"),
    ("maj7", &[X, at(0), at(2), at(1), at(2), at(0)], "-13241"),
    ("sus4", &[X, at(0), at(2), at(2), at(3), at(0)], "-12341"),
    ("sus2", &[X, at(0), at(2), at(2), at(0), at(0)], "-13411"),
    ("m7b5", &[X, at(0), at(1), at(0), at(1), X], "-1324-"),
    ("dim", &[X, at(0), at(1), at(2), at(1), X], "-1243-"),
    ("dim7", &[X, at(0), at(1), at(-1), at(1), X], "-2314-"),
    ("9", &[X, at(0), at(-1), at(0), at(0), at(0)], "-21333"),
    ("aug", &[X, at(0), at(-1), at(-2), at(-2), X], "-4312-"),
    ("5", &[X, at(0), at(2), at(2), X, X], "-134--"),
];

/// Shapes of a ukulele with the root on the highest string.
const UKULELE_SHAPES: [Movable; 4] = [
    ("", &[at(2), at(1), at(0), at(0)], "3211"),
    ("m", &[at(2), at(0), at(0), at(0)], "3111"),
    ("7", &[at(0), at(1), at(0), at(0)], "1211"),
    ("m7", &[at(0), at(0), at(0), at(0)], "1111"),
];

fn open(list: &[Open], chord: &Chord) -> Option<Fingering> {
    let same = |name: &str| {
        let other = Chord::parse(name, Naming::English).ok()?;
        let bass = |c: &Chord| c.bass().map(super::Note::place);
        let same = other.root().place() == chord.root().place()
            && other.tones() == chord.tones()
            && bass(&other) == bass(chord);
        same.then_some(())
    };
    list.iter().find_map(|(name, frets, fingers)| {
        same(name)?;
        Some(Fingering::parse(frets).ok()?.fingers(fingers))
    })
}

/// The shape for a chord where its root lies on `string`, and the fret of the root.
fn moved(
    shapes: &[Movable],
    string: usize,
    chord: &Chord,
    tuning: &Tuning,
) -> Option<(u8, Fingering)> {
    let open = tuning.height(string, 0)?;
    let above = (i32::from(chord.root().place()) - open).rem_euclid(12);
    let shape = shapes.iter().find(|(name, ..)| {
        let known = Chord::parse(&format!("C{name}"), Naming::English);
        known.is_ok_and(|known| known.tones() == chord.tones())
    });
    let (_, frets, fingers) = shape?;
    let lowest = frets.iter().flatten().min().copied().unwrap_or(0);
    let mut root = i8::try_from(above).ok()?;
    // A shape has no open strings: the finger across them would lie on none.
    if root + lowest < 1 {
        root += 12;
    }
    let stops = frets.iter().map(|fret| match fret {
        Some(fret) => u8::try_from(root + fret).map_or(Stop::Muted, Stop::Fret),
        None => Stop::Muted,
    });
    let stops: Vec<_> = stops.collect();
    let fingering = Fingering::new(&stops).ok()?.fingers(fingers);
    Some((u8::try_from(root).ok()?, fingering))
}

pub(super) fn fingering(chord: &Chord, tuning: &Tuning) -> Option<Fingering> {
    let (list, shapes): (&[Open], Vec<(&[Movable], usize)>) = if *tuning == Tuning::guitar() {
        (&GUITAR, vec![(&ON_E, 0), (&ON_A, 1)])
    } else if *tuning == Tuning::ukulele() {
        (&UKULELE, vec![(&UKULELE_SHAPES, 3)])
    } else {
        return None;
    };
    if let Some(found) = open(list, chord) {
        return Some(found);
    }
    if chord
        .bass()
        .is_some_and(|b| b.place() != chord.root().place())
    {
        return None;
    }
    let shapes = shapes.into_iter();
    let found = shapes.filter_map(|(shapes, string)| moved(shapes, string, chord, tuning));
    found.min_by_key(|(fret, _)| *fret).map(|(_, found)| found)
}

/// Every chord of the lists with its tuning, for the test of all of them.
#[cfg(test)]
pub(super) fn all() -> Vec<(String, Tuning)> {
    let mut names = Vec::new();
    for (list, shapes, tuning) in [
        (
            &GUITAR[..],
            [&ON_E[..], &ON_A[..]].concat(),
            Tuning::guitar(),
        ),
        (&UKULELE[..], UKULELE_SHAPES.to_vec(), Tuning::ukulele()),
    ] {
        names.extend(
            list.iter()
                .map(|(name, ..)| ((*name).into(), tuning.clone())),
        );
        for (kind, ..) in shapes {
            for place in 0..12 {
                let root = super::Note::usual(place, false);
                names.push((format!("{root}{kind}"), tuning.clone()));
            }
        }
    }
    names
}
