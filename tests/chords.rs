//! Chords, tablature and songs (`chords@v1`) without a window. It also writes pictures to
//! `target/gallery/chords/`.
#![cfg(feature = "chords")]
// Helpers of a test are test code too. A test may write its pictures and measure time.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]

use std::time::{Duration, Instant};

use rune_kit_extended::model::chords::{Chord, Fingering, MOST_BYTES, Naming, Song, Tab, Tuning};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Runtime, Tx, col, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::chords::{
    ChordDiagram, SongEvent, SongState, SongView, TabState, TabView,
};
use rune_kit_extended::view::messages::german;

#[path = "support/window.rs"]
mod window;
use window::{click, nodes, save, settle};

const RIFF: &str = "
   Am                 G
e|--------5h8p5-----|---3-----3---|
B|-----5--------8---|-----3-3-----|
G|--5/7------7b9r7--|:0--0--0-----|
D|--7~--------------|------------:|
A|------------------|--x--x-------|
E|--5---------------|--3-----<12>-|
  1 2 3 4
  |    H  |  |  |   |  |  |  |  |";

const SONG: &str = "{title: Shenandoah}
{subtitle: Folk song}
{composer: traditional}
{key: C}
{time: 4/4}
{tempo: 72}
{capo: 2}
{start_of_verse: Verse 1}
Oh Shenandoah, I [F]long to [C]hear you
Away, you [F]rolling [C]river
[Am7]    [Dsus4/F#]    [G]
{end_of_verse}
{comment: with all voices}
{start_of_chorus}
A[Am]way, I'm [F]bound a[Caug7/G]way
Across the [G7]wide Mis[C]souri
{end_of_chorus}
{start_of_tab}
e|-0-1-3-|
B|-1-----|
{end_of_tab}
{start_of_grid}
| F . C . | F . Cmaj7 . | C/G . G7 . | C . . . |
{end_of_grid}";

struct App {
    dark: bool,
    german: bool,
    tab: Option<TabState>,
    song: Option<SongState>,
    chords: Vec<(Chord, Fingering)>,
    events: Vec<SongEvent>,
}

fn page(app: &App, _: &mut Cx<App>) -> El {
    let mut kit = Kit::neutral(app.dark);
    if app.german {
        kit = german(kit);
    }
    let chords = app.chords.iter().enumerate().map(|(at, (chord, fingers))| {
        let view = ChordDiagram::new(fingers).chord(chord);
        view.strings(&Tuning::guitar())
            .build(format!("chord-{at}"), &kit)
    });
    let chords: Vec<_> = chords.collect();
    let tab = app.tab.as_ref().map(|_| {
        let view = TabView::new(
            |a: &App| a.tab.as_ref().unwrap(),
            |a| a.tab.as_mut().unwrap(),
        );
        view.build(app, &kit)
    });
    let song = app.song.as_ref().map(|_| {
        let view = SongView::new(
            |a: &App| a.song.as_ref().unwrap(),
            |a| a.song.as_mut().unwrap(),
        );
        view.on_event(|a: &mut App, event, _: &mut Tx| a.events.push(event))
            .build(app, &kit)
    });
    let mut whole = col()
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(20.0)
        .gap(16.0);
    if !chords.is_empty() {
        whole = whole.child(row().self_stretch().flex_wrap().gap(16.0).children(chords));
    }
    whole.children(tab).children(song)
}

fn empty() -> App {
    App {
        dark: false,
        german: false,
        tab: None,
        song: None,
        chords: Vec::new(),
        events: Vec::new(),
    }
}

fn chords(names: &[&str]) -> App {
    let of = |name: &&str| {
        let chord = Chord::parse(name, Naming::English).unwrap();
        let fingers = Fingering::known(&chord, &Tuning::guitar()).unwrap();
        (chord, fingers)
    };
    App {
        chords: names.iter().map(of).collect(),
        ..empty()
    }
}

fn riff(text: &str) -> App {
    App {
        tab: Some(TabState::new("riff", "Riff", Tab::parse(text).unwrap())),
        ..empty()
    }
}

fn song(text: &str) -> App {
    let song = Song::parse(text, Naming::English).unwrap();
    App {
        song: Some(SongState::new("song", song)),
        ..empty()
    }
}

fn open(app: App, size: (f32, f32)) -> Runtime<App> {
    let mut rt = Runtime::new(app, page, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn labels(rt: &mut Runtime<App>) -> Vec<String> {
    let all = nodes(rt).into_iter();
    all.filter_map(|n| n["name"].as_str().map(str::to_owned))
        .collect()
}

fn starts(said: &[String], expected: &[&str]) {
    for expected in expected {
        let found = said.iter().any(|l| l.starts_with(expected));
        assert!(found, "{expected}: {said:#?}");
    }
}

#[test]
fn crd051_a_voice_reads_every_string_of_a_fingering() {
    let said = labels(&mut open(chords(&["Am", "F"]), (600.0, 300.0)));
    let expected = [
        "A minor: string 6 not played, string 5 open",
        "F major: barre at fret 1 from string 6 to 1",
    ];
    starts(&said, &expected);
}

#[test]
fn crd052_a_voice_reads_a_tablature_bar_by_bar() {
    let mut app = riff(RIFF);
    app.tab.as_mut().unwrap().set_current(Some(1));
    let said = labels(&mut open(app, (900.0, 400.0)));
    starts(&said, &["Riff", "Bar 1, ", "Bar 2, repeat from here"]);
    assert!(said.iter().any(|l| l.contains("now")), "{said:#?}");
}

#[test]
fn crd053_a_voice_reads_a_song_with_the_chord_before_its_words() {
    let said = labels(&mut open(song(SONG), (700.0, 1400.0)));
    let expected = [
        "Shenandoah",
        "Verse 1",
        "Oh Shenandoah, I, F major: long to, C major: hear you",
        "A minor 7, D suspended 4 over F sharp",
        "Chorus",
        "with all voices",
    ];
    starts(&said, &expected);
}

#[test]
fn crd043_the_buttons_move_the_chords_and_say_so() {
    let mut rt = open(song(SONG), (700.0, 1400.0));
    click(&mut rt, "song/higher");
    click(&mut rt, "song/higher");
    let state = rt.state.song.as_ref().unwrap();
    assert_eq!(state.steps(), 2);
    assert_eq!(state.shown().key().unwrap().name(Naming::English), "D");
    let expected = "Oh Shenandoah, I, G major: long to, D major: hear you";
    starts(&labels(&mut rt), &[expected]);
    click(&mut rt, "song/lower");
    click(&mut rt, "song/fingers");
    assert!(!rt.state.song.as_ref().unwrap().shows_fingerings());
    assert!(rt.find("song/fingerings").is_none());
    let events = [
        SongEvent::Moved(1),
        SongEvent::Moved(2),
        SongEvent::Moved(1),
        SongEvent::Fingerings(false),
    ];
    assert_eq!(rt.state.events, events);
    for _ in 0..14 {
        click(&mut rt, "song/lower");
    }
    assert_eq!(rt.state.song.as_ref().unwrap().steps(), -11);
}

#[test]
fn crd054_the_words_follow_the_language_of_the_kit() {
    let mut app = song(SONG);
    app.german = true;
    let read = Song::parse(SONG, Naming::English).unwrap();
    app.song = Some(SongState::new("song", read).naming(Naming::German));
    let said = labels(&mut open(app, (700.0, 1400.0)));
    starts(&said, &["Refrain", "Oh Shenandoah, I, F Dur: long to"]);
}

/// The right edge of the widest element.
fn widest(rt: &Runtime<App>) -> f32 {
    let all = rt.elements();
    let edges = all.iter().map(|e| e.rect[0] + e.rect[2]);
    edges.fold(0.0, f32::max)
}

#[test]
fn crd045_everything_fits_on_a_phone() {
    for app in [song(SONG), riff(RIFF), chords(&["C", "G", "Am", "F", "Dm"])] {
        let mut rt = open(app, (360.0, 2200.0));
        settle(&mut rt);
        assert!(widest(&rt) <= 360.5, "{}", widest(&rt));
    }
}

#[test]
fn crd033_hostile_texts_do_not_hold_the_window() {
    let many = |piece: &str| piece.repeat(MOST_BYTES / piece.len() - 1);
    let songs = [
        many("a\u{301}\u{302}\u{303}"),
        many("[Am]a"),
        many("\u{202e}\u{200b}"),
        many("W"),
        many("a b "),
        many("[C]a\n[F#m7b5/C#] "),
        format!("{{title:{}}}\nx", many("W").split_at(30000).0),
        format!("{{sog}}\n{}", "| A . | B\n".repeat(560)),
        format!("{{sot}}\n{}", "|\t-\u{301}\n".repeat(560)),
    ];
    for text in songs {
        let Ok(song) = Song::parse(&text, Naming::English) else {
            continue;
        };
        let app = App {
            song: Some(SongState::new("song", song)),
            ..empty()
        };
        let start = Instant::now();
        let _rt = open(app, (500.0, 900.0));
        let took = start.elapsed();
        assert!(took < Duration::from_secs(4), "{took:?}: {text:.20}");
    }
    let line = |fret: &str| {
        format!(
            "e|{}|\nB|{}|",
            fret.repeat(700),
            "-".repeat(700 * fret.len())
        )
    };
    for text in [line("9-"), line("5h7p5-"), line("1|"), line("-")] {
        let Ok(tab) = Tab::parse(&text) else { continue };
        let app = App {
            tab: Some(TabState::new("riff", "Riff", tab)),
            ..empty()
        };
        let start = Instant::now();
        let _rt = open(app, (500.0, 900.0));
        let took = start.elapsed();
        assert!(took < Duration::from_secs(4), "{took:?}: {text:.20}");
    }
}

#[cfg(feature = "export")]
/// The application under its key with all texts of its song copied.
fn copied(key: &str, text: &str) -> String {
    let mut app = empty();
    let song = Song::parse(text, Naming::English).unwrap();
    app.song = Some(SongState::new(key, song));
    let mut rt = open(app, (900.0, 1400.0));
    let all = rt.elements();
    let first = all.iter().find(|e| e.text.as_deref() == Some("Start"));
    let [x, y, w, h] = first.unwrap().rect;
    rt.pointer_down(x + w / 2.0, y + h / 2.0);
    rt.pointer_up(x + w / 2.0, y + h / 2.0);
    settle(&mut rt);
    for letter in ['a', 'c'] {
        let mut keys = KeyEvent::from(Key::Command(letter));
        keys.mods.cmd = true;
        rt.key(keys);
        rt.frame(1.0 / 60.0);
    }
    rt.take_copy_request().unwrap().content().text().to_owned()
}

#[test]
fn txc018_a_song_is_copied_whole_whatever_its_key_is() {
    let text = "{title: Start}\n[C]My [G]river\nplain words";
    for key in ["song", "fingering-song", "a/b", "x/fingerings"] {
        assert_eq!(
            copied(key, text),
            "Start\n[C]My [G]river\nplain words",
            "{key}"
        );
    }
}

#[test]
fn txc018_a_chord_over_a_space_keeps_it() {
    let text = "{title: Start}\nI [C] long to\nriver [C] [G]\n[Am7]    [G]\n\
        {start_of_grid}\n| F . | C . |\n{end_of_grid}";
    let got = copied("song", text);
    let lines: Vec<&str> = got.lines().collect();
    assert_eq!(lines[1..4], ["I [C] long to", "river [C] [G]", "[Am7] [G]"]);
    assert_eq!(lines.last(), Some(&"| F . | C . |"), "{got}");
}

#[test]
fn crd044_tablature_and_song_go_into_a_table() {
    use rune_kit_extended::model::export::SheetCell;
    use rune_kit_extended::model::time::Zone;
    use rune_kit_extended::view::export::Exportable;

    let kit = Kit::neutral(false);
    let mut state = song(SONG).song.unwrap();
    state.move_to(2);
    assert_eq!(state.export_name(&kit), "Shenandoah");
    let sheet = state.export_sheet(&Zone::utc(), &kit).unwrap();
    let text = |words: &str| SheetCell::Text(words.into());
    let row = [
        text("Verse 1"),
        text("G D"),
        text("Oh Shenandoah, I long to hear you"),
    ];
    assert_eq!(sheet.rows[0], row);
    let state = riff(RIFF).tab.unwrap();
    let sheet = state.export_sheet(&Zone::utc(), &kit).unwrap();
    assert_eq!(state.export_name(&kit), "Riff");
    let first = [SheetCell::Integer(1), SheetCell::Integer(1), text("Am")];
    assert_eq!(sheet.rows[0][..3], first);
}

#[test]
fn crd040_pictures() {
    let names = ["C", "Am", "D7", "F", "Bbm7", "G", "E", "F#m7b5", "Csus4"];
    for (name, dark, wide) in [
        ("light", false, 760.0),
        ("dark", true, 760.0),
        ("narrow", false, 360.0),
    ] {
        let tall = if wide < 400.0 { 1.6 } else { 1.0 };
        let with = |app: App| App {
            dark,
            german: dark,
            ..app
        };
        let mut tab = riff(RIFF);
        tab.tab.as_mut().unwrap().set_current(Some(2));
        for (part, app, high) in [
            ("chords", chords(&names), 330.0),
            ("tab", tab, 420.0),
            ("song", song(SONG), 1000.0),
        ] {
            let size = (wide, high * tall);
            let mut rt = open(with(app), size);
            save(&mut rt, size, "chords", &format!("{part}-{name}"));
        }
    }
}
