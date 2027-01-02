//! `chords@v1`: pictures of fingerings, tablature and songs.

use rune_kit::Kit;
use rune_kit_extended::model::chords::{Fingering, Naming, Song, TabNote, Touch, Tuning};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::view::chords::{
    ChordDiagram, SongEvent, SongState, SongView, TabState, TabView,
};
use rune_kit_extended::view::export::{
    ExportFailure, ExportFile, ExportFormat, ExportState, Exportable, Exporter,
};
use rune_kit_extended::view::messages::ChordMessages;
use serde_json::Value;

use crate::chords::{SONG, chord, fingering, on_first, song, tab};
use crate::support;
use crate::window::*;

const SIZE: (f32, f32) = (900.0, 1_600.0);

struct Page {
    kit: Kit,
    song: SongState,
    tab: TabState,
    shows_tab: bool,
    events: Vec<SongEvent>,
    export: ExportState,
    files: Vec<Result<ExportFile, ExportFailure>>,
}

fn view(page: &Page, _: &mut Cx<Page>) -> El {
    let exporter = Exporter::new(
        |page: &Page| &page.export,
        |page: &mut Page| &mut page.export,
    )
    .on_file(|page: &mut Page, file, _| page.files.push(file));
    let shown = if page.shows_tab {
        let view = TabView::new(|page: &Page| &page.tab, |page: &mut Page| &mut page.tab)
            .build(page, &page.kit);
        exporter.attach(page, &page.kit, "export", |page: &Page| &page.tab, view)
    } else {
        let view = SongView::new(|page: &Page| &page.song, |page: &mut Page| &mut page.song)
            .toolbar(true)
            .on_event(|page: &mut Page, event, _| page.events.push(event))
            .build(page, &page.kit);
        exporter.attach(page, &page.kit, "export", |page: &Page| &page.song, view)
    };
    col()
        .w_full()
        .h_full()
        .child(shown)
        .children(exporter.layer(page))
}

fn open(kit: Kit, song: SongState, tab: Option<TabState>, size: (f32, f32)) -> Runtime<Page> {
    let shows_tab = tab.is_some();
    let tab =
        tab.unwrap_or_else(|| TabState::new("t", "Riff", crate::chords::tab(&on_first("-1-"))));
    let page = Page {
        kit,
        song,
        tab,
        shows_tab,
        events: Vec::new(),
        export: ExportState::new("file"),
        files: Vec::new(),
    };
    let mut rt = Runtime::new(page, view, size, Env::new(false, 1.0));
    support::settle(&mut rt);
    rt
}

fn sing(text: &str) -> Runtime<Page> {
    open(
        Kit::neutral(false),
        SongState::new("s", song(text)),
        None,
        SIZE,
    )
}

fn riff(text: &str, width: f32) -> Runtime<Page> {
    open(
        Kit::neutral(false),
        SongState::new("s", song("a")),
        Some(TabState::new("t", "Riff", tab(text))),
        (width, 1_200.0),
    )
}

/// What the elements of lists say, in their order.
fn items(rt: &mut Runtime<Page>) -> Vec<String> {
    with_role(rt, "list-item")
        .iter()
        .map(|n| n["name"].as_str().unwrap_or("").to_owned())
        .collect()
}

#[track_caller]
fn item(rt: &mut Runtime<Page>, words: &str) -> Value {
    let all = with_role(rt, "list-item");
    all.iter()
        .find(|n| n["name"].as_str().is_some_and(|s| s.contains(words)))
        .unwrap_or_else(|| panic!("no {words} in {all:#?}"))
        .clone()
}

// --- Fingerings ---

type Build = fn(ChordDiagram) -> ChordDiagram;

fn picture(of: &Fingering, build: Build) -> (Runtime<Sheet>, Vec<[u8; 4]>) {
    let of = of.clone();
    let mut rt = look_at(Kit::neutral(false), (200.0, 220.0), move |kit| {
        build(ChordDiagram::new(&of)).build("f", kit)
    });
    let seen = pixels(&mut rt, (200, 220));
    (rt, seen)
}

/// `CRD-040`, J3.1: open and muted strings, frets, fingers and barres are each seen, and the number of a higher first fret.
#[test]
fn crd040_a_fingering_is_drawn() {
    let plain = |text: &str| picture(&fingering(text), |d| d).1;
    let first = plain("x32010");
    for other in ["032010", "x3201x", "x32020", "x3201"] {
        assert!(plain(other) != first, "{other} looks the same");
    }
    let fingers = picture(&fingering("x32010").fingers("-32-1-"), |d| d).1;
    assert!(fingers != first, "the fingers are not seen");
    let barre = |fingers: &str| picture(&fingering("133211").fingers(fingers), |d| d).1;
    assert!(barre("134211") != barre("134256"), "the barre is not seen");
    // The same shape four frets higher differs only by the number of its first fret.
    assert!(
        plain("x13331") != plain("x57775"),
        "the number of the first fret is not seen"
    );
    assert!(plain("x57775") != plain("x68886"));
}

/// `CRD-040`: for the left hand the picture is mirrored. Without numbers and letters it is that of the mirrored stops.
#[test]
fn crd040_the_left_hand_has_a_mirrored_picture() {
    let left = picture(&fingering("x32010"), |d| d.left_handed(true)).1;
    let mirrored = picture(&fingering("01023x"), |d| d).1;
    let differ = left
        .iter()
        .zip(&mirrored)
        .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 48))
        .count();
    assert!(differ < 30, "{differ} points differ");
    assert!(left != picture(&fingering("x32010"), |d| d).1);
}

/// `CRD-051`, quality (inclusivity), J3.3: a fingering is a picture whose name holds the chord, the barres and every string.
#[test]
fn crd051_a_fingering_is_said() {
    let words = ChordMessages::default();
    let f = fingering("133211").fingers("134211");
    let of = f.clone();
    let mut rt = look_at(Kit::neutral(false), (200.0, 220.0), move |kit| {
        ChordDiagram::new(&of).chord(&chord("F")).build("f", kit)
    });
    let images = with_role(&mut rt, "image");
    assert_eq!(images.len(), 1, "{images:?}");
    let name = images[0]["name"].as_str().unwrap().to_owned();
    assert!(
        name.contains(&words.say(&chord("F"), Naming::English)),
        "{name}"
    );
    assert!(name.contains(&words.say_fingers(&f)), "{name}");
    assert!(
        name.to_lowercase()
            .contains(&fixed_words(&words.barre).to_lowercase()),
        "{name}"
    );
    let open = words.say_fingers(&fingering("x32010").fingers("-32-1-"));
    for part in [&words.string_muted, &words.string_open, &words.string_fret] {
        assert!(
            open.to_lowercase()
                .contains(&fixed_words(part).to_lowercase()),
            "{part} in {open}"
        );
    }
    for digit in ["3", "2", "1"] {
        assert!(open.contains(digit));
    }
}

// --- Tablature ---

const BARS: &str = "Am          Slowly now\ne|:-0---3h5-|-5b7-:|-1-|\nB|:-1-------|-----:|-x-|\nG|:-2-------|-----:|---|\nD|:---------|-----:|---|\n";

/// `CRD-041`: each way of playing and each fret is seen.
#[test]
fn crd041_the_ways_of_playing_are_drawn() {
    let look = |line: &str| {
        let mut rt = riff(&on_first(line), 400.0);
        pixels(&mut rt, (400, 1_200))
    };
    for (plain, played) in [
        ("-5-7-", "-5h7-"),
        ("-7-5-", "-7p5-"),
        ("-5-7-", "-5/7-"),
        ("-7-5-", "-7\\5-"),
        ("-7---", "-7~--"),
        ("-7---", "-7b9-"),
        ("-5---", "-(5)-"),
        ("-12--", "-<12>-"),
        ("-12--", "-t12-"),
        ("-7---", "-x---"),
        ("-7---", "-8---"),
    ] {
        assert!(look(plain) != look(played), "{played} looks like {plain}");
    }
}

/// `CRD-041`, `CRD-052`, J4.2: the host marks one beat; it has a ground, and a voice says it.
#[test]
fn crd041_one_beat_is_marked() {
    let words = ChordMessages::default();
    let marked = fixed_words(&words.current);
    let mut rt = riff(BARS, 800.0);
    let plain = pixels(&mut rt, (800, 1_200));
    assert!(items(&mut rt).iter().all(|name| !name.contains(&marked)));
    let beats = rt.state.tab.tab().beats().count();
    let mut seen = Vec::new();
    for beat in 0..beats {
        rt.update(|page, _| page.tab.set_current(Some(beat)));
        support::settle(&mut rt);
        assert_eq!(rt.state.tab.current(), Some(beat));
        let now = pixels(&mut rt, (800, 1_200));
        assert!(
            now != plain && !seen.contains(&now),
            "beat {beat} is not marked"
        );
        let said: Vec<String> = items(&mut rt)
            .into_iter()
            .filter(|name| name.contains(&marked))
            .collect();
        assert_eq!(said.len(), 1, "{said:?}");
        seen.push(now);
    }
}

/// `CRD-052`, J3.3: a tablature is a list of bars that say their number, their repeats and their notes.
#[test]
fn crd052_bars_are_said() {
    let words = ChordMessages::default();
    let mut rt = riff(BARS, 800.0);
    let all = items(&mut rt);
    assert_eq!(all.len(), 3, "{all:?}");
    for (at, name) in all.iter().enumerate() {
        assert!(name.contains(&(at + 1).to_string()), "{name}");
    }
    assert!(
        all[0].contains(&fixed_words(&words.repeat_begins))
            && all[1].contains(&fixed_words(&words.repeat_ends))
    );
    assert!(
        !all[2].contains(&fixed_words(&words.repeat_begins))
            && !all[2].contains(&fixed_words(&words.repeat_ends))
    );
    let tab = rt.state.tab.tab().clone();
    let bars: Vec<usize> = tab.beats().map(|(bar, _)| bar).collect();
    for (bar, beat) in tab.beats() {
        let at = bar - bars[0];
        for note in beat.notes() {
            assert!(
                all[at].contains(&words.say_tab_note(note)),
                "{} in {}",
                words.say_tab_note(note),
                all[at]
            );
        }
        assert!(all[at].contains(beat.words().trim()));
    }
    let played = words.say_tab_note(&TabNote::new(1, 5).touch(Touch::Vibrato));
    assert!(
        played.contains(&words.touch(Touch::Vibrato)) && played.contains('5'),
        "{played}"
    );
}

/// `CRD-025`, J2.1, J3.1: bars go on below; none is left out and none is wider than the window.
#[test]
fn crd025_bars_go_on_in_the_next_line() {
    let bar = "-0---3---5---3-";
    let lines: Vec<String> = ["e", "B", "G", "D", "A", "E"]
        .iter()
        .map(|name| format!("{name}|{}", format!("{bar}|").repeat(12)))
        .collect();
    let long = format!(
        "e|{}|\nB|{}|\nG|{}|\nD|{}|\n",
        "-7".repeat(120),
        "--".repeat(120),
        "--".repeat(120),
        "--".repeat(120)
    );
    let mut high = Vec::new();
    for width in [360.0, 500.0, 800.0, 1_400.0] {
        let mut rt = riff(&lines.join("\n"), width);
        assert_fits(&rt, width);
        let bars = items(&mut rt);
        assert_eq!(bars.len(), 12, "at {width}");
        assert!(
            bars.iter()
                .zip(1..)
                .all(|(name, number): (&String, usize)| name.contains(&number.to_string())),
            "{bars:?}"
        );
        let all = with_role(&mut rt, "list-item");
        let bottom = all
            .iter()
            .map(|n| bounds(n)[1] + bounds(n)[3])
            .fold(0.0, f32::max);
        high.push(bottom);
        // A bar that is wider than the room goes on between two beats, and each note is still said.
        let mut rt = riff(&long, width);
        assert_fits(&rt, width);
        let note = ChordMessages::default().say_tab_note(&TabNote::new(1, 7));
        assert_eq!(
            items(&mut rt).join(" ").matches(&note).count(),
            120,
            "at {width}"
        );
    }
    assert!(
        high.windows(2).all(|two| two[0] >= two[1]) && high[0] > high[3] + 50.0,
        "{high:?}"
    );
}

/// `CRD-025`: words over a beat that are wider than a line end early for the eye and are said as a whole.
#[test]
fn crd025_long_words_are_said_as_a_whole() {
    let words = format!("Begin {}finish", "on and ".repeat(40));
    let mut rt = riff(&format!("{words}\n{}", on_first("-1-")), 360.0);
    assert_fits(&rt, 360.0);
    assert!(items(&mut rt)[0].contains(&words), "{:?}", items(&mut rt));
}

// --- Songs ---

/// `CRD-042`, `CRD-053`, J3.1, J3.3: a song shows its details and credits, and its lines say their chords before their words.
#[test]
fn crd042_a_song_is_shown() {
    let words = ChordMessages::default();
    let mut rt = sing(SONG);
    for text in [
        "The Hill",
        "A walk",
        "Nobody",
        "Somebody",
        "2026 Nobody",
        "3/4",
        "90",
        "Verse 1",
        "Softly",
    ] {
        assert!(says(&mut rt, text), "{text} is not shown");
    }
    assert!(
        !support::names(&mut rt, "image").is_empty(),
        "the fingerings"
    );
    let line = item(&mut rt, "hill I")["name"].as_str().unwrap().to_owned();
    let mut from = 0;
    for part in [
        &*words.say(&chord("G"), Naming::English),
        "Over the",
        &words.say(&chord("C"), Naming::English),
        "hill I",
        &words.say(&chord("G"), Naming::English),
        "go",
    ] {
        let at = line[from..]
            .find(part)
            .unwrap_or_else(|| panic!("{part} in this order in {line}"));
        from += at + part.len();
    }
    assert!(!with_role(&mut rt, "list").is_empty());
    let verse = bounds(&item(&mut rt, "hill I"));
    let chorus = bounds(&item(&mut rt, "Oh the"));
    let left = |rt: &mut Runtime<Page>, [_, y, _, h]: [f32; 4]| {
        let seen = pixels(rt, (900, 1_600));
        let ground = seen[(y as usize + 1) * 900 + 899];
        let rows = y as usize..(y + h) as usize;
        (0..900)
            .find(|x| rows.clone().any(|row| seen[row * 900 + x] != ground))
            .unwrap()
    };
    // The line at the left of the chorus is where the verse begins or right of it; the words of the chorus stand further in.
    let (one, other) = (left(&mut rt, verse), left(&mut rt, chorus));
    assert!(
        chorus[0] > verse[0] + 2.0 || one != other,
        "the chorus looks like a verse: {verse:?} {chorus:?}"
    );
}

/// `CRD-053`, quality (inclusivity), J3.3: the lines of a section are a list, and each line has its words as its name.
#[test]
fn crd053_lines_are_a_list() {
    let mut rt =
        sing("{sov: First}\n[G]one [C]two\nwithout a chord\n{eov}\n{soc}\n[D]three\n{eoc}");
    assert!(!with_role(&mut rt, "list").is_empty());
    let all = items(&mut rt);
    for words in [&["one", "two"][..], &["without a chord"], &["three"]] {
        let lines = all
            .iter()
            .filter(|name| words.iter().all(|word| name.contains(word)))
            .count();
        assert_eq!(lines, 1, "{words:?} in {all:?}");
    }
    let chord_name = ChordMessages::default().say(&chord("D"), Naming::English);
    assert!(
        all.iter()
            .any(|name| name.find(&chord_name) < name.find("three") && name.contains(&chord_name)),
        "{all:?}"
    );
}

/// `CRD-042`, `CRD-045`: a long line goes on below with its chords, also at 360 points.
#[test]
fn crd042_a_long_line_goes_on_below() {
    let text = format!(
        "{{title: {}}}\n{}\n",
        "A long title ".repeat(12),
        "[G]over the [C]hills and [D7]far away ".repeat(12)
    );
    let long = open(
        Kit::neutral(false),
        SongState::new("s", song(&text)),
        None,
        (360.0, 2_000.0),
    );
    let one = song("[G]over the [C]hills");
    let mut long = long;
    let mut short = open(
        Kit::neutral(false),
        SongState::new("s", one),
        None,
        (360.0, 2_000.0),
    );
    assert_fits(&long, 360.0);
    let (high, low) = (
        bounds(&item(&mut long, "hills"))[3],
        bounds(&item(&mut short, "hills"))[3],
    );
    assert!(high > low * 3.0, "{high} and {low}");
}

/// `CRD-045`, J3.1: at 360 points nothing is wider than the window but what is kept as it is written.
#[test]
fn crd045_a_song_fits_a_phone() {
    for kit in [
        Kit::neutral(false),
        Kit::neutral(true)
            .with_ext(ChordMessages::german())
            .with_touch_controls(true),
    ] {
        let mut rt = open(kit, SongState::new("s", song(SONG)), None, (360.0, 3_000.0));
        assert_fits(&rt, 360.0);
        assert!(says(&mut rt, "hill I"));
    }
    let word = "x".repeat(300);
    let rt = open(
        Kit::neutral(false),
        SongState::new("s", song(&format!("[C]{word} [G]b"))),
        None,
        (360.0, 1_000.0),
    );
    assert_fits(&rt, 360.0);
}

/// `CRD-031`, `CRD-043`, J3.2: the chords move by half steps with the buttons, no further than eleven, and that is said and reported.
#[test]
fn crd043_the_chords_are_moved() {
    let words = ChordMessages::default();
    let mut rt = sing(SONG);
    announced(&mut rt);
    support::click(&mut rt, "s/higher");
    assert_eq!(
        (rt.state.song.steps(), rt.state.events.last()),
        (1, Some(&SongEvent::Moved(1)))
    );
    assert!(!rt.take_announcements().is_empty(), "the new place is said");
    support::click(&mut rt, "s/higher");
    assert!(
        says(&mut rt, &words.say(&chord("A"), Naming::English)),
        "G is A now"
    );
    assert!(
        says(&mut rt, &fixed_words(&words.tab_stays)),
        "the view says that the tablature stays"
    );
    for _ in 0..15 {
        support::click(&mut rt, "s/higher");
    }
    assert_eq!(rt.state.song.steps(), 11);
    // By keyboard to the other end.
    support::tab_to(&mut rt, "s/lower");
    for _ in 0..30 {
        support::press(&mut rt, Key::Enter);
    }
    assert_eq!(
        (rt.state.song.steps(), rt.state.events.last()),
        (-11, Some(&SongEvent::Moved(-11)))
    );
    // By touch one step back.
    let button = support::rect(&rt, "s/higher");
    support::tap(&mut rt, button, 1.0);
    assert_eq!(rt.state.song.steps(), -10);
    assert_eq!(
        rt.state.song.song(),
        &song(SONG),
        "the song of the host stays"
    );
}

/// `CRD-043`, J3.2: the fingerings are hidden and shown again by pointer, touch and keyboard.
#[test]
fn crd043_the_fingerings_are_hidden() {
    let mut rt = sing(SONG);
    assert!(rt.state.song.shows_fingerings() && rt.find("s/fingerings").is_some());
    support::click(&mut rt, "s/fingers");
    assert!(!rt.state.song.shows_fingerings() && rt.find("s/fingerings").is_none());
    assert_eq!(rt.state.events.last(), Some(&SongEvent::Fingerings(false)));
    support::tab_to(&mut rt, "s/fingers");
    support::press(&mut rt, Key::Enter);
    assert!(rt.state.song.shows_fingerings());
    let button = support::rect(&rt, "s/fingers");
    support::tap(&mut rt, button, 1.0);
    assert!(!rt.state.song.shows_fingerings());
}

/// `CRD-033`, `[limits]`: no more than 40 fingerings stand above a song.
#[test]
fn crd033_forty_fingerings_stand_above_a_song() {
    let mut text = String::new();
    for root in ["C", "D", "E", "F", "G", "A", "B"] {
        for quality in ["", "m", "7", "m7", "maj7", "sus4", "6"] {
            text.push_str(&format!("[{root}{quality}]word "));
        }
        text.push('\n');
    }
    let read = song(&text);
    let known = read
        .chords()
        .iter()
        .filter(|c| Fingering::known(c, &Tuning::guitar()).is_some())
        .count();
    let mut rt = sing(&text);
    support::settle(&mut rt);
    let shown = (0..200)
        .filter(|n| rt.find(&format!("s/fingering/{n}")).is_some())
        .count();
    assert!(
        shown > 0 && shown <= 40 && (known <= 40 || shown == 40),
        "{shown} of {known}"
    );
}

/// `CRD-003`, J4.1: the song has German names and fingerings for a ukulele when the host chooses them.
#[test]
fn crd003_names_and_tuning_are_chosen() {
    let words = ChordMessages::default();
    let mut rt = sing("[B]one [G]two");
    let before = pixels(&mut rt, (900, 1_600));
    rt.update(|page, _| page.song.set_naming(Naming::German));
    support::settle(&mut rt);
    assert!(says(&mut rt, &words.say(&chord("B"), Naming::German)));
    assert!(before != pixels(&mut rt, (900, 1_600)), "H is not seen");
    let fingerings = support::names(&mut rt, "image");
    rt.update(|page, _| page.song.set_tuning(Tuning::ukulele()));
    support::settle(&mut rt);
    assert_ne!(fingerings, support::names(&mut rt, "image"));
}

/// `CRD-044`, `[view]`, J4.4: a tablature has a row for each note, a song one for each line in the shown key, and both a picture.
#[test]
fn crd044_tablature_and_song_are_exported() {
    let words = ChordMessages::default();
    let kit = Kit::neutral(false);
    let riff_state = TabState::new("t", "Riff", tab(BARS));
    let sheet = riff_state.export_sheet(&Zone::utc(), &kit).unwrap();
    let titles: Vec<&str> = sheet.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            &words.column_bar,
            &words.column_beat,
            &words.column_chords,
            &words.column_string,
            &words.column_fret,
            &words.column_touch
        ]
    );
    assert_eq!(
        sheet.rows.len(),
        riff_state
            .tab()
            .beats()
            .map(|(_, beat)| beat.notes().len())
            .sum::<usize>()
    );
    let mut state = SongState::new(
        "s",
        song("{key: G}\n{sov: Verse 1}\n[G]one [C]two\n[D]three\n{eov}"),
    );
    let rows = |state: &SongState| -> Vec<Vec<String>> {
        let sheet = state.export_sheet(&Zone::utc(), &kit).unwrap();
        assert_eq!(
            sheet
                .columns
                .iter()
                .map(|c| c.title.as_str())
                .collect::<Vec<_>>(),
            [
                &words.column_section,
                &words.column_chords,
                &words.column_words
            ]
        );
        sheet
            .rows
            .iter()
            .map(|row| row.iter().map(|c| c.words().to_string()).collect())
            .collect()
    };
    let first = rows(&state);
    assert_eq!(first.len(), 2);
    assert!(
        first[0][0].contains("Verse 1")
            && first[0][1].contains('G')
            && first[0][2].contains("one two"),
        "{first:?}"
    );
    state.move_to(2);
    let moved = rows(&state);
    assert!(
        moved[0][1].contains('A') && moved[0][1].contains('D') && moved[1][1].contains('E'),
        "{moved:?}"
    );

    let song_page = sing(SONG);
    for mut rt in [song_page, riff(BARS, 800.0)] {
        for format in [ExportFormat::Csv, ExportFormat::Svg] {
            support::click(&mut rt, "export/export-trigger");
            let end = format!("/{}", format.extension());
            let item = rt
                .elements()
                .iter()
                .filter_map(|e| e.key.clone())
                .find(|key| key.ends_with(&end));
            support::click(
                &mut rt,
                &item.unwrap_or_else(|| panic!("no {end} in the menu")),
            );
            let file = rt.state.files.pop().expect("no file was made").unwrap();
            assert!(file.format == format && !file.bytes.is_empty());
            assert!(
                format == ExportFormat::Csv
                    || String::from_utf8_lossy(&file.bytes).contains("<svg")
            );
        }
    }
}

/// `CRD-054`, J3.1: every word of the library comes from `ChordMessages`, in both languages.
#[test]
fn crd054_texts_are_english_and_german() {
    let german = ChordMessages::german();
    assert_both_languages(&ChordMessages::default(), &german);
    let kit = Kit::neutral(true).with_ext(ChordMessages::german());
    let mut rt = open(
        kit,
        SongState::new("s", song("{sov}\n[Am]Wort\n{eov}")),
        None,
        SIZE,
    );
    for name in [
        &german.higher,
        &german.lower,
        &german.say(&chord("Am"), Naming::English),
    ] {
        assert!(says(&mut rt, name), "{name}");
    }
    assert_ne!(
        german.say(&chord("Am"), Naming::English),
        ChordMessages::default().say(&chord("Am"), Naming::English)
    );
}

/// `CRD-054`, `ACA-022` of `action-approval@v2`: hidden signs in the texts of an author are shown by their code.
#[test]
fn crd054_hidden_signs_are_shown_by_their_code() {
    let code = "\u{2039}U+202E\u{203A}";
    for text in [
        "{title: a\u{202E}b}\n[C]c",
        "{artist: a\u{202E}b}\n[C]c",
        "{soc: a\u{202E}b}\n[C]c\n{eoc}",
        "{comment: a\u{202E}b}\n[C]c",
        "[C]a\u{202E}b",
        "{copyright: a\u{202E}b}\n[C]c",
        "{start_of_abc}\na\u{202E}b\n{end_of_abc}",
    ] {
        let mut rt = sing(text);
        assert!(
            says(&mut rt, code) && !says(&mut rt, "\u{202E}"),
            "{text:?}"
        );
    }
    let state = |title: &str, text: &str| TabState::new("t", title, tab(text));
    for state in [
        state("a\u{202E}b", &on_first("-1-")),
        state("Riff", &format!("a\u{202E}b\n{}", on_first("-1-"))),
    ] {
        let mut rt = open(
            Kit::neutral(false),
            SongState::new("s", song("a")),
            Some(state),
            SIZE,
        );
        assert!(says(&mut rt, code) && !says(&mut rt, "\u{202E}"));
    }
}

/// `CRD-033`, J3.4: texts at the limit are laid out. Their time is measured elsewhere.
#[test]
fn crd033_hostile_texts_are_laid_out() {
    let most = 32_000;
    for text in [
        "x".repeat(most),
        "[C]".repeat(1_500),
        "e\u{301}".repeat(most / 3),
        "[C]a ".repeat(1_500),
        "{comment: a}\n".repeat(599),
    ] {
        let read: Song = song(&text);
        let mut rt = open(
            Kit::neutral(false),
            SongState::new("s", read),
            None,
            (360.0, 800.0),
        );
        support::settle(&mut rt);
        assert!(!rt.elements().is_empty());
    }
}

/// The leftmost, upper, rightmost and lower point at which two pictures of the same window differ.
fn extent(one: &[[u8; 4]], other: &[[u8; 4]], width: usize) -> [usize; 4] {
    let places = (0..one.len()).filter(|at| one[*at] != other[*at]);
    let area = places.fold([usize::MAX, usize::MAX, 0, 0], |[l, t, r, b], at| {
        let (x, y) = (at % width, at / width);
        [l.min(x), t.min(y), r.max(x), b.max(y)]
    });
    assert!(area[0] != usize::MAX, "both look the same");
    area
}

/// `CRD-042`: a chord stands over the syllable where it begins, also where a line goes on below. Another chord and
/// another letter below it show where both stand.
#[test]
fn crd042_a_chord_stands_over_its_syllable() {
    let long = "over the hill and far away ".repeat(4);
    for (before, width) in [("", 900_u32), ("over the ", 900), ("o", 900), (&*long, 360)] {
        let look = |text: &str| {
            let mut state = SongState::new("s", song(text));
            state.show_fingerings(false);
            let mut rt = open(Kit::neutral(false), state, None, (width as f32, 800.0));
            pixels(&mut rt, (width, 800))
        };
        let plain = look(&format!("{before}[D]hill"));
        let chord = extent(&plain, &look(&format!("{before}[E]hill")), width as usize);
        let word = extent(&plain, &look(&format!("{before}[D]mill")), width as usize);
        assert!(
            chord[0].abs_diff(word[0]) <= 8,
            "behind {before:?}: the chord at {chord:?}, its syllable at {word:?}"
        );
        assert!(
            chord[3] <= word[1] + 2 && word[1] - chord[3].min(word[1]) < 30,
            "behind {before:?}: the chord at {chord:?}, its syllable at {word:?}"
        );
    }
}

/// `CRD-040`: a barre goes over its strings. Without the first string it is much shorter, where a finger alone would
/// change one dot.
#[test]
fn crd040_a_barre_goes_over_its_strings() {
    let wide = |stops: &str, one: &str, other: &str| {
        let look = |fingers: &str| picture(&fingering(stops).fingers(fingers), |d| d).1;
        let [left, _, right, _] = extent(&look(one), &look(other), 200);
        right - left
    };
    assert_eq!(fingering("133211").fingers("134211").barres().len(), 1);
    let dot = wide("x32010", "-32-1-", "-42-1-");
    let barre = wide("133211", "134211", "234211");
    assert!(barre >= 2 * dot, "{barre} for a barre and {dot} for a dot");
}

/// `CRD-040`: for the left hand the numbers are not mirrored.
#[test]
fn crd040_numbers_are_not_mirrored() {
    let unlike = |one: &[[u8; 4]], other: &[[u8; 4]]| {
        one.iter()
            .zip(other)
            .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 48))
            .count()
    };
    let flip = |picture: &[[u8; 4]]| -> Vec<[u8; 4]> {
        picture
            .chunks(200)
            .flat_map(|row| row.iter().rev().copied())
            .collect()
    };
    let right = picture(&fingering("x32010").fingers("-32-1-"), |d| d).1;
    let left = picture(&fingering("x32010").fingers("-32-1-"), |d| {
        d.left_handed(true)
    })
    .1;
    let turned = picture(&fingering("01023x").fingers("-1-23-"), |d| d).1;
    let (same, mirrored) = (unlike(&left, &turned), unlike(&left, &flip(&right)));
    assert!(same < mirrored, "{same} and {mirrored} points differ");
    // The number of the first fret adds to what differs from the mirrored picture.
    let from_mirror = |stops: &str| {
        let right = picture(&fingering(stops), |d| d).1;
        let left = picture(&fingering(stops), |d| d.left_handed(true)).1;
        unlike(&left, &flip(&right))
    };
    let (low, high) = (from_mirror("x13331"), from_mirror("x57775"));
    assert!(high > low, "{high} with a number and {low} without");
}

/// `CRD-032`: words at a chord that is not understood, and in a section that is not closed, are shown.
#[test]
fn crd032_what_is_not_understood_is_shown() {
    let mut rt = sing("one\n[Zorro]three\n{zorro: 7}\n{soc}\n[C]two");
    for words in ["one", "three", "two"] {
        assert!(says(&mut rt, words), "{words} is not shown");
    }
}
