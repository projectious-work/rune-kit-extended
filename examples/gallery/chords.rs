//! The page `chords`: a song with its chords, a tablature and fingerings (`chords@v1`).

use rune::{El, Tx, col, row};
use rune_kit_extended::model::base::SourceMistake;
use rune_kit_extended::model::chords::{Chord, Fingering, Naming, Song, Tab, Tuning};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::chords::{
    ChordDiagram, SongEvent, SongState, SongView, TabState, TabView,
};
use rune_kit_extended::view::messages::ChordMessages;

use super::patterns::{button, note, words};
use super::written::{self, COLUMN_ROWS, Kind, Several, Written};
use super::{Gallery, export, layout, shell, space};

/// A song of the nineteenth century, whose writer nobody knows.
const SONG: &str = "{title: Shenandoah}
{subtitle: Folk song from North America}
{composer: traditional}
{key: C}
{time: 4/4}
{tempo: 72}

{start_of_verse: Verse 1}
Oh, Shenan[C]doah, I [F]long to [C]hear you
A[Am]way, you [F]rolling [C]river
Oh, Shenan[Am]doah, I [F]long to [C]hear you
{end_of_verse}

{start_of_chorus}
A[Am]way, I'm [F]bound a[C]way
Across the [G7]wide Mis[C]souri
{end_of_chorus}

{start_of_grid: Between the verses}
| C . F . | C . . . | Am . F . | G7 . C . |
{end_of_grid}
";

/// A blues pattern, made up for this page.
const RIFF: &str = "
  A7                      D7
e|-----------------------|------------------5h8-5--|
B|-----------------------|-----7-7-----7----------8|
G|-----2-2-----0h2-2-----|-----5-5-----5-----------|
D|-----2-2-----2-2---2h4-|-0---------0-----7b9r7---|
A|-0---------0-----------|-------------------------|
E|-----------------------|-------------------------|

  E7                  A7
e|-------------------|-----------------|
B|-----0-0-----3-----|--5~-------------|
G|-----1-1-----1-----|--6-----2-1-0----|
D|-----0-0-----0-----|--5-----------2--|
A|-----2-2-----2-----|--7--------------|
E|-0---------0---3/5-|--5-----------x--|";

/// What the field of the page holds at first.
const FIRST: &str = "{title: Amazing Grace}
{lyricist: John Newton, 1779}
{key: G}

[G]Amazing grace, how [C]sweet the [G]sound
That saved a wretch like [D7]me
I [G]once was lost, but [C]now am [G]found
Was [Em]blind, but [D7]now I [G]see";

/// The instruments of the page.
const INSTRUMENTS: [(&str, &str); 2] = [("Guitar", "guitar"), ("Ukulele", "ukulele")];

/// The chords of each line of fingerings.
const FINGERINGS: [(&str, &str, &str); 2] = [
    ("guitar", "Guitar", "C Am D7 F Bbm7 F#m7b5 Csus4"),
    ("left", "Guitar for the left hand", "C G D"),
];
const SMALL: (&str, &str, &str) = ("ukulele", "Ukulele", "C G Am F");
/// The most chords of a line.
const MOST: usize = 24;

static SONGS: Kind<Song> = Kind {
    label: "Song in ChordPro",
    read: |text| {
        let read = Song::parse(text, Naming::English);
        read.map_err(|error| error.mistake(text, ChordMessages::default().fault(&error)))
    },
    suggest: |text, caret| Song::suggest(text, caret, Naming::English, &str::to_owned),
    hints: |_| Song::writing_hints(&str::to_owned),
};
static TABS: Kind<Tab> = Kind {
    label: "Tablature",
    read: |text| {
        let read = Tab::parse(text);
        read.map_err(|error| error.mistake(text, ChordMessages::default().fault(&error)))
    },
    suggest: |text, caret| Tab::suggest(text, caret, &str::to_owned),
    hints: |_| Tab::hints(&str::to_owned),
};

/// Names of chords with a fingering for each.
type Known = Vec<(Chord, Fingering)>;
static GUITAR: Kind<Known> = Kind {
    label: "Chords",
    read: |text| fingered(text, &Tuning::guitar()),
    suggest: |text, caret| Chord::suggest(text, caret, Naming::English, &str::to_owned),
    hints: |_| Chord::hints(&str::to_owned),
};
static UKULELE: Kind<Known> = Kind {
    label: "Chords",
    read: |text| fingered(text, &Tuning::ukulele()),
    suggest: |text, caret| Chord::suggest(text, caret, Naming::English, &str::to_owned),
    hints: |_| Chord::hints(&str::to_owned),
};

/// Reads names of chords with spaces or commas between them.
fn fingered(text: &str, tuning: &Tuning) -> Result<Known, SourceMistake> {
    let between = |c: char| c.is_whitespace() || c == ',';
    let mut known = Known::new();
    let mut from = 0;
    for name in text.split_inclusive(between) {
        let word = name.trim_end_matches(between);
        let place = from..from + word.len();
        from += name.len();
        if word.is_empty() {
            continue;
        }
        if known.len() == MOST {
            return Err(SourceMistake::new(place, "These are too many chords."));
        }
        let chord = Chord::parse(word, Naming::English).map_err(|error| {
            SourceMistake::new(place.clone(), ChordMessages::default().fault(&error))
        })?;
        let none = || SourceMistake::new(place, "No fingering is known for this chord.");
        let fingering = Fingering::known(&chord, tuning).ok_or_else(none)?;
        known.push((chord, fingering));
    }
    Ok(known)
}

/// The state of the page.
pub struct Chords {
    song: SongState,
    song_text: Written<Song>,
    german: bool,
    ukulele: bool,
    said: String,
    riff: TabState,
    riff_text: Written<Tab>,
    guitar: Several<Known>,
    small: Several<Known>,
    /// The last text that was a song.
    own: SongState,
    own_text: Written<Song>,
    told: String,
}

impl Chords {
    /// The page as it is first shown. `None` would be a mistake in this file.
    pub fn new() -> Option<Chords> {
        let mut song_text = Written::new(&SONGS, SONG).with_help();
        let mut riff_text = Written::new(&TABS, RIFF.trim_start_matches('\n'));
        let mut own_text = Written::new(&SONGS, FIRST);
        Some(Chords {
            song: SongState::new("chord-song", song_text.read()?),
            song_text,
            german: false,
            ukulele: false,
            said: "The chords stand as they are written.".into(),
            riff: TabState::new("riff", "Slow blues", riff_text.read()?),
            riff_text,
            guitar: Several::new(&GUITAR, FINGERINGS.map(|(_, _, names)| names))?,
            small: Several::new(&UKULELE, [SMALL.2])?,
            own: SongState::new("own-song", own_text.read()?),
            own_text,
            told: ALL_READ.into(),
        })
    }

    /// Draws the text of the first song.
    fn sing(&mut self) {
        if let Some(song) = self.song_text.read() {
            self.song.set_song(song);
        }
    }

    /// Draws the text of the tablature.
    fn strum(&mut self) {
        if let Some(tab) = self.riff_text.read() {
            self.riff.set_tab(tab);
        }
    }

    /// Draws the song of the user, and tells what in it was not read.
    fn read(&mut self) {
        let Some(song) = self.own_text.read() else {
            return;
        };
        let texts = ChordMessages::default();
        let first = song.hints().first().map(|hint| texts.hint(hint));
        self.told = first.unwrap_or_else(|| ALL_READ.into());
        self.own.set_song(song);
    }
}

const ALL_READ: &str = "Everything was read.";

/// The state of the page. The page asks only while it is there.
fn own(g: &Gallery) -> &Chords {
    g.chords.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Chords {
    g.chords.as_mut().unwrap_or_else(|| unreachable!())
}

fn stacked(k: &Kit, parts: impl IntoIterator<Item = El>) -> El {
    let parts: Vec<_> = parts.into_iter().collect();
    col().self_stretch().gap(space::of(k).group).children(parts)
}

fn told(g: &mut Gallery, event: SongEvent, _: &mut Tx) {
    own_mut(g).said = match event {
        SongEvent::Moved(0) => "The chords stand as they are written.".into(),
        SongEvent::Moved(steps) => format!("The chords are moved by {steps} half steps."),
        SongEvent::Fingerings(true) => "The fingerings are shown.".into(),
        SongEvent::Fingerings(false) => "The fingerings are hidden.".into(),
        // Also what a later version adds.
        _ => return,
    };
}

/// A song that moves to other keys.
pub fn song(state: &Gallery, k: &Kit) -> El {
    let Some(page) = &state.chords else {
        return col();
    };
    let titles = INSTRUMENTS.map(|(title, _)| title);
    let choice = SegmentedControl::new(&titles, Some(usize::from(page.ukulele)))
        .label("Instrument")
        .key("chord-song/instrument");
    let mut choice = layout::choice(k, choice, 220.0);
    for (at, (_, id)) in INSTRUMENTS.iter().enumerate() {
        choice = choice.segment_key(at, format!("chord-song/{id}"));
    }
    let choice = choice.on_pick(|g: &mut Gallery, at, _| {
        let page = own_mut(g);
        page.ukulele = at == 1;
        page.song.set_tuning(if page.ukulele {
            Tuning::ukulele()
        } else {
            Tuning::guitar()
        });
    });
    let german = shell::switch(k, page.german)
        .label("German names of the notes")
        .on_toggle(|g: &mut Gallery| {
            let page = own_mut(g);
            page.german ^= true;
            page.song.set_naming(if page.german {
                Naming::German
            } else {
                Naming::English
            });
        })
        .build(k)
        .key("chord-song/german");
    let view = SongView::new(|g| &own(g).song, |g| &mut own_mut(g).song)
        .on_event(told)
        .build(state, k);
    let lead = "Read from a ChordPro text. The buttons beside the title move the chords to a key that suits the voice.";
    let text = written::editor(
        state,
        k,
        ("chord-song/source", COLUMN_ROWS),
        &page.song_text,
        |g| Some(&mut own_mut(g).song_text),
        |g| own_mut(g).sing(),
    );
    let view = export::on(state, k, "chord-song", |g| &own(g).song, view);
    let parts = [
        words(k, lead),
        layout::controls(k, [choice.build(k), german]),
        layout::with_values(k, view, text),
        note(k, "chord-song/said", &page.said),
    ];
    stacked(k, parts)
}

/// Moves the beat that sounds.
fn step(g: &mut Gallery, by: isize) {
    let riff = &mut own_mut(g).riff;
    let count = riff.tab().beats().count();
    let next = match riff.current() {
        None => Some(0),
        Some(at) => at.checked_add_signed(by),
    };
    riff.set_current(next.filter(|at| *at < count));
}

/// A tablature whose beats a visitor steps through.
pub fn riff(state: &Gallery, k: &Kit) -> El {
    let Some(page) = &state.chords else {
        return col();
    };
    let controls = layout::controls(
        k,
        [
            button(k, "riff/on", "Next beat", |g| step(g, 1)),
            button(k, "riff/back", "Beat back", |g| step(g, -1)),
        ],
    );
    let count = page.riff.tab().beats().count();
    let said = page.riff.current().map_or_else(
        || "No beat is marked.".to_owned(),
        |at| format!("Beat {} of {count}", at + 1),
    );
    let view = TabView::new(|g| &own(g).riff, |g| &mut own_mut(g).riff).build(state, k);
    let lead = "Read from a tablature as it stands on web pages. Each line is a string, each number a fret; the host names the beat that sounds.";
    let text = written::editor(
        state,
        k,
        ("riff/source", COLUMN_ROWS),
        &page.riff_text,
        |g| Some(&mut own_mut(g).riff_text),
        |g| own_mut(g).strum(),
    );
    let parts = [
        words(k, lead),
        controls,
        export::on(state, k, "riff", |g| &own(g).riff, view),
        text,
        note(k, "riff/said", &said),
    ];
    stacked(k, parts)
}

/// Fingerings that the library knows, for two instruments and both hands.
pub fn fingerings(state: &Gallery, k: &Kit) -> El {
    let Some(page) = &state.chords else {
        return col();
    };
    let block = |(id, name): (&str, &str), known: &Known, tuning: &Tuning, text: Vec<El>| {
        let shown = known.iter().enumerate().map(|(at, (chord, fingering))| {
            let view = ChordDiagram::new(fingering)
                .chord(chord)
                .strings(tuning)
                .left_handed(id == "left");
            view.build(format!("fingering/{id}/{at}"), k)
        });
        let line = row()
            .self_stretch()
            .flex_wrap()
            .gap(space::of(k).group)
            .children(shown.collect::<Vec<_>>());
        let body = col()
            .self_stretch()
            .gap(space::of(k).related)
            .child(line)
            .children(text);
        layout::block(k, name, body)
    };
    let mut blocks = Vec::new();
    for (at, (id, name, _)) in FINGERINGS.into_iter().enumerate() {
        let text = page.guitar.parts(
            state,
            k,
            (&format!("fingering/{id}"), name),
            at,
            |g| &mut own_mut(g).guitar,
            |_, _| {},
        );
        let known = page.guitar.value(at);
        blocks.push(block((id, name), known, &Tuning::guitar(), text));
    }
    let (id, name, _) = SMALL;
    let text = page.small.parts(
        state,
        k,
        (&format!("fingering/{id}"), name),
        0,
        |g| &mut own_mut(g).small,
        |_, _| {},
    );
    let known = page.small.value(0);
    blocks.push(block((id, name), known, &Tuning::ukulele(), text));
    stacked(k, blocks)
}

/// A field for a song of the user, and the song.
pub fn yours(state: &Gallery, k: &Kit) -> El {
    let Some(page) = &state.chords else {
        return col();
    };
    let field = written::editor(
        state,
        k,
        ("own-song/source", COLUMN_ROWS),
        &page.own_text,
        |g| Some(&mut own_mut(g).own_text),
        |g| own_mut(g).read(),
    );
    let view = SongView::new(|g| &own(g).own, |g| &mut own_mut(g).own).build(state, k);
    let lead = "Chords stand in square brackets before the syllable where they begin, directives such as {title: ...} in braces.";
    let parts = [
        words(k, lead),
        field,
        note(k, "own-song/said", &page.told),
        export::on(state, k, "own-song", |g| &own(g).own, view),
    ];
    stacked(k, parts)
}
